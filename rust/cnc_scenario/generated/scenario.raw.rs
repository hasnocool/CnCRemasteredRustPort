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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type GameType = libc::c_char;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_LAN: GameType = 1;
pub const GameType_GAME_INTERNET: GameType = 2;
pub const GameType_GAME_MODEM: GameType = 3;
pub const GameType_GAME_SKIRMISH: GameType = 4;
pub const GameType_GAME_COUNT: GameType = 5;
pub const GameType_GAME_FIRST: GameType = 0;
pub type DirType = libc::c_char;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 1;
pub const DirType_DIR_E: DirType = 2;
pub const DirType_DIR_SE: DirType = 3;
pub const DirType_DIR_S: DirType = 4;
pub const DirType_DIR_SW: DirType = 5;
pub const DirType_DIR_W: DirType = 6;
pub const DirType_DIR_NW: DirType = 7;
pub const DirType_DIR_COUNT: DirType = 8;
pub const DirType_DIR_FIRST: DirType = 0;
pub unsafe fn Cell_X_36(mut c: i16) -> i32 {
    return (((c as u16) as i32) & (127));
}
pub unsafe fn Cell_Y_37(mut c: i16) -> i32 {
    return ((((c as u16) as i32) >> (7)) & (127));
}
pub unsafe fn XY_Cell_38(mut x: i32, mut y: i32) -> i16 {
    return (((((((y) & (127)) as u16) as i32) << (7)) | ((((x) & (127)) as u16) as i32)) as i16);
}
pub unsafe fn Cell_Coord_39(mut c: i16) -> u32 {
    return (c as u32);
}
pub type VQType = i32;
pub const VQType_VQ_NONE: VQType = -1;
pub const VQType_VQ_AAGUN: VQType = 0;
pub const VQType_VQ_MIG: VQType = 1;
pub const VQType_VQ_SFROZEN: VQType = 2;
pub const VQType_VQ_AIRFIELD: VQType = 3;
pub const VQType_VQ_BATTLE: VQType = 4;
pub const VQType_VQ_BMAP: VQType = 5;
pub const VQType_VQ_BOMBRUN: VQType = 6;
pub const VQType_VQ_DPTHCHRG: VQType = 7;
pub const VQType_VQ_GRVESTNE: VQType = 8;
pub const VQType_VQ_MONTPASS: VQType = 9;
pub const VQType_VQ_MTNKFACT: VQType = 10;
pub const VQType_VQ_CRONTEST: VQType = 11;
pub const VQType_VQ_OILDRUM: VQType = 12;
pub const VQType_VQ_ALLYEND: VQType = 13;
pub const VQType_VQ_RADRRAID: VQType = 14;
pub const VQType_VQ_SHIPYARD: VQType = 15;
pub const VQType_VQ_SHORBOMB: VQType = 16;
pub const VQType_VQ_SITDUCK: VQType = 17;
pub const VQType_VQ_SLNTSRVC: VQType = 18;
pub const VQType_VQ_SNOWBASE: VQType = 19;
pub const VQType_VQ_EXECUTE: VQType = 20;
pub const VQType_VQ_TITLE: VQType = 21;
pub const VQType_VQ_NUKESTOK: VQType = 22;
pub const VQType_VQ_V2ROCKET: VQType = 23;
pub const VQType_VQ_SEARCH: VQType = 24;
pub const VQType_VQ_BINOC: VQType = 25;
pub const VQType_VQ_ELEVATOR: VQType = 26;
pub const VQType_VQ_FROZEN: VQType = 27;
pub const VQType_VQ_MCV: VQType = 28;
pub const VQType_VQ_SHIPSINK: VQType = 29;
pub const VQType_VQ_SOVMCV: VQType = 30;
pub const VQType_VQ_TRINITY: VQType = 31;
pub const VQType_VQ_ALLYMORF: VQType = 32;
pub const VQType_VQ_APCESCPE: VQType = 33;
pub const VQType_VQ_BRDGTILT: VQType = 34;
pub const VQType_VQ_CRONFAIL: VQType = 35;
pub const VQType_VQ_STRAFE: VQType = 36;
pub const VQType_VQ_DESTROYR: VQType = 37;
pub const VQType_VQ_DOUBLE: VQType = 38;
pub const VQType_VQ_FLARE: VQType = 39;
pub const VQType_VQ_SNSTRAFE: VQType = 40;
pub const VQType_VQ_LANDING: VQType = 41;
pub const VQType_VQ_ONTHPRWL: VQType = 42;
pub const VQType_VQ_OVERRUN: VQType = 43;
pub const VQType_VQ_SNOWBOMB: VQType = 44;
pub const VQType_VQ_SOVCEMET: VQType = 45;
pub const VQType_VQ_TAKE_OFF: VQType = 46;
pub const VQType_VQ_TESLA: VQType = 47;
pub const VQType_VQ_SOVIET8: VQType = 48;
pub const VQType_VQ_SPOTTER: VQType = 49;
pub const VQType_VQ_SCENE1: VQType = 50;
pub const VQType_VQ_SCENE2: VQType = 51;
pub const VQType_VQ_SCENE4: VQType = 52;
pub const VQType_VQ_SOVFINAL: VQType = 53;
pub const VQType_VQ_ASSESS: VQType = 54;
pub const VQType_VQ_SOVIET10: VQType = 55;
pub const VQType_VQ_DUD: VQType = 56;
pub const VQType_VQ_MCV_LAND: VQType = 57;
pub const VQType_VQ_MCVBRDGE: VQType = 58;
pub const VQType_VQ_PERISCOP: VQType = 59;
pub const VQType_VQ_SHORBOM1: VQType = 60;
pub const VQType_VQ_SHORBOM2: VQType = 61;
pub const VQType_VQ_SOVBATL: VQType = 62;
pub const VQType_VQ_SOVTSTAR: VQType = 63;
pub const VQType_VQ_AFTRMATH: VQType = 64;
pub const VQType_VQ_SOVIET11: VQType = 65;
pub const VQType_VQ_MASASSLT: VQType = 66;
pub const VQType_VQ_REDINTRO: VQType = 67;
pub const VQType_VQ_SOVIET1: VQType = 68;
pub const VQType_VQ_SOVIET2: VQType = 69;
pub const VQType_VQ_SOVIET3: VQType = 70;
pub const VQType_VQ_SOVIET4: VQType = 71;
pub const VQType_VQ_SOVIET5: VQType = 72;
pub const VQType_VQ_SOVIET6: VQType = 73;
pub const VQType_VQ_SOVIET7: VQType = 74;
pub const VQType_VQ_INTRO_MOVIE: VQType = 75;
pub const VQType_VQ_AVERTED: VQType = 76;
pub const VQType_VQ_COUNTDWN: VQType = 77;
pub const VQType_VQ_MOVINGIN: VQType = 78;
pub const VQType_VQ_ALLIED10: VQType = 79;
pub const VQType_VQ_ALLIED12: VQType = 80;
pub const VQType_VQ_ALLIED5: VQType = 81;
pub const VQType_VQ_ALLIED6: VQType = 82;
pub const VQType_VQ_ALLIED8: VQType = 83;
pub const VQType_VQ_TANYA1: VQType = 84;
pub const VQType_VQ_TANYA2: VQType = 85;
pub const VQType_VQ_ALLY10B: VQType = 86;
pub const VQType_VQ_ALLY11: VQType = 87;
pub const VQType_VQ_ALLY14: VQType = 88;
pub const VQType_VQ_ALLY9: VQType = 89;
pub const VQType_VQ_SPY: VQType = 90;
pub const VQType_VQ_TOOFAR: VQType = 91;
pub const VQType_VQ_SOVIET12: VQType = 92;
pub const VQType_VQ_SOVIET13: VQType = 93;
pub const VQType_VQ_SOVIET9: VQType = 94;
pub const VQType_VQ_BEACHEAD: VQType = 95;
pub const VQType_VQ_SOVIET14: VQType = 96;
pub const VQType_VQ_SIZZLE: VQType = 97;
pub const VQType_VQ_SIZZLE2: VQType = 98;
pub const VQType_VQ_ANTEND: VQType = 99;
pub const VQType_VQ_ANTINTRO: VQType = 100;
pub const VQType_VQ_RETALIATION_ALLIED1: VQType = 101;
pub const VQType_VQ_RETALIATION_ALLIED2: VQType = 102;
pub const VQType_VQ_RETALIATION_ALLIED3: VQType = 103;
pub const VQType_VQ_RETALIATION_ALLIED4: VQType = 104;
pub const VQType_VQ_RETALIATION_ALLIED5: VQType = 105;
pub const VQType_VQ_RETALIATION_ALLIED6: VQType = 106;
pub const VQType_VQ_RETALIATION_ALLIED7: VQType = 107;
pub const VQType_VQ_RETALIATION_ALLIED8: VQType = 108;
pub const VQType_VQ_RETALIATION_ALLIED9: VQType = 109;
pub const VQType_VQ_RETALIATION_ALLIED10: VQType = 110;
pub const VQType_VQ_RETALIATION_SOVIET1: VQType = 111;
pub const VQType_VQ_RETALIATION_SOVIET2: VQType = 112;
pub const VQType_VQ_RETALIATION_SOVIET3: VQType = 113;
pub const VQType_VQ_RETALIATION_SOVIET4: VQType = 114;
pub const VQType_VQ_RETALIATION_SOVIET5: VQType = 115;
pub const VQType_VQ_RETALIATION_SOVIET6: VQType = 116;
pub const VQType_VQ_RETALIATION_SOVIET7: VQType = 117;
pub const VQType_VQ_RETALIATION_SOVIET8: VQType = 118;
pub const VQType_VQ_RETALIATION_SOVIET9: VQType = 119;
pub const VQType_VQ_RETALIATION_SOVIET10: VQType = 120;
pub const VQType_VQ_RETALIATION_WINA: VQType = 121;
pub const VQType_VQ_RETALIATION_WINS: VQType = 122;
pub const VQType_VQ_RETALIATION_ANTS: VQType = 123;
pub const VQType_VQ_COUNT: VQType = 124;
pub const VQType_VQ_FIRST: VQType = 0;
pub type DiffType = u8;
pub const DiffType_DIFF_EASY: DiffType = 0;
pub const DiffType_DIFF_NORMAL: DiffType = 1;
pub const DiffType_DIFF_HARD: DiffType = 2;
pub const DiffType_DIFF_COUNT: DiffType = 3;
pub const DiffType_DIFF_FIRST: DiffType = 0;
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
pub type PlayerColorType = libc::c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
pub type ScenarioPlayerEnum = libc::c_char;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NONE: ScenarioPlayerEnum = -1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_SPAIN: ScenarioPlayerEnum = 0;
pub const ScenarioPlayerEnum_SCEN_PLAYER_GREECE: ScenarioPlayerEnum = 1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_USSR: ScenarioPlayerEnum = 2;
pub const ScenarioPlayerEnum_SCEN_PLAYER_JP: ScenarioPlayerEnum = 3;
pub const ScenarioPlayerEnum_SCEN_PLAYER_2PLAYER: ScenarioPlayerEnum = 4;
pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 5;
pub const ScenarioPlayerEnum_SCEN_PLAYER_COUNT: ScenarioPlayerEnum = 6;
pub const ScenarioPlayerEnum_SCEN_PLAYER_FIRST: ScenarioPlayerEnum = 0;
pub type ScenarioDirEnum = libc::c_char;
pub const ScenarioDirEnum_SCEN_DIR_NONE: ScenarioDirEnum = -1;
pub const ScenarioDirEnum_SCEN_DIR_EAST: ScenarioDirEnum = 0;
pub const ScenarioDirEnum_SCEN_DIR_WEST: ScenarioDirEnum = 1;
pub const ScenarioDirEnum_SCEN_DIR_COUNT: ScenarioDirEnum = 2;
pub const ScenarioDirEnum_SCEN_DIR_FIRST: ScenarioDirEnum = 0;
pub type ScenarioVarEnum = libc::c_char;
pub const ScenarioVarEnum_SCEN_VAR_NONE: ScenarioVarEnum = -1;
pub const ScenarioVarEnum_SCEN_VAR_A: ScenarioVarEnum = 0;
pub const ScenarioVarEnum_SCEN_VAR_B: ScenarioVarEnum = 1;
pub const ScenarioVarEnum_SCEN_VAR_C: ScenarioVarEnum = 2;
pub const ScenarioVarEnum_SCEN_VAR_D: ScenarioVarEnum = 3;
pub const ScenarioVarEnum_SCEN_VAR_COUNT: ScenarioVarEnum = 4;
pub const ScenarioVarEnum_SCEN_VAR_LOSE: ScenarioVarEnum = 5;
pub const ScenarioVarEnum_SCEN_VAR_FIRST: ScenarioVarEnum = 0;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type FacingType = libc::c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type WaypointEnum = u8;
pub const WaypointEnum_WAYPT_HOME: WaypointEnum = 98;
pub const WaypointEnum_WAYPT_REINF: WaypointEnum = 99;
pub const WaypointEnum_WAYPT_SPECIAL: WaypointEnum = 100;
pub const WaypointEnum_WAYPT_COUNT: WaypointEnum = 101;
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
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_E6: InfantryType = 5;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 6;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub type StructType = libc::c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_PILLBOX: StructType = 0;
pub const StructType_STRUCT_COUNT: StructType = 1;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type LandType = libc::c_char;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_RIVER: LandType = 7;
pub const LandType_LAND_COUNT: LandType = 8;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_ANIM: RTTIType = 2;
pub const RTTIType_RTTI_BUILDING: RTTIType = 3;
pub const RTTIType_RTTI_BULLET: RTTIType = 4;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 5;
pub const RTTIType_RTTI_UNIT: RTTIType = 6;
pub const RTTIType_RTTI_VESSEL: RTTIType = 7;
pub const RTTIType_RTTI_COUNT: RTTIType = 8;
pub type TActionType = libc::c_char;
pub const TActionType_TACTION_NONE: TActionType = -1;
pub const TActionType_TACTION_ALLOWWIN: TActionType = 0;
pub const TActionType_TACTION_LOSE: TActionType = 1;
pub const TActionType_TACTION_SET_GLOBAL: TActionType = 2;
pub const TActionType_TACTION_TEXT_TRIGGER: TActionType = 3;
pub const TActionType_TACTION_COUNT: TActionType = 4;
pub const TActionType_TACTION_FIRST: TActionType = 0;
pub type TMissionType = libc::c_char;
pub const TMissionType_TMISSION_NONE: TMissionType = -1;
pub const TMissionType_TMISSION_SET_GLOBAL: TMissionType = 0;
pub const TMissionType_TMISSION_COUNT: TMissionType = 1;
pub const TMissionType_TMISSION_FIRST: TMissionType = 0;
pub type VoxType = libc::c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_ACCOMPLISHED: VoxType = 0;
pub const VoxType_VOX_FAIL: VoxType = 1;
pub const VoxType_VOX_COUNT: VoxType = 2;
pub const VoxType_VOX_FIRST: VoxType = 0;
pub type MouseType = libc::c_char;
pub const MouseType_MOUSE_NONE: MouseType = -1;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub const MouseType_MOUSE_COUNT: MouseType = 1;
pub const MouseType_MOUSE_FIRST: MouseType = 0;
pub type AttachType = libc::c_char;
pub const AttachType_ATTACH_NONE: AttachType = -1;
pub const AttachType_ATTACH_GENERAL: AttachType = 0;
pub const AttachType_ATTACH_HOUSE: AttachType = 1;
pub const AttachType_ATTACH_MAP: AttachType = 2;
pub const AttachType_ATTACH_COUNT: AttachType = 3;
pub const AttachType_ATTACH_FIRST: AttachType = 0;
pub type MPGameModeType = libc::c_char;
pub const MPGameModeType_MULTI_NONE: MPGameModeType = -1;
pub const MPGameModeType_MULTI_AND: MPGameModeType = 0;
pub const MPGameModeType_MULTI_LINKED: MPGameModeType = 1;
pub const MPGameModeType_MULTI_ONLY: MPGameModeType = 2;
pub const MPGameModeType_MULTI_COUNT: MPGameModeType = 3;
pub const MPGameModeType_MULTI_FIRST: MPGameModeType = 0;
pub type KeyNumType = u8;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_ESC: KeyNumType = 27;
pub const KeyNumType_KN_RETURN: KeyNumType = 13;
pub const KeyNumType_KN_LEFT: KeyNumType = 37;
pub const KeyNumType_KN_RIGHT: KeyNumType = 39;
pub const KeyNumType_KN_COUNT: KeyNumType = 40;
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
pub struct INIClass {}
impl INIClass {
    pub unsafe fn Load_1(this: *mut Self, mut _a0: *mut ::libc::c_void) -> bool {
        return false;
    }
    pub unsafe fn Load_2(this: *mut Self, mut _a0: *mut ::libc::c_void, mut _a1: bool) -> bool {
        return false;
    }
    pub unsafe fn Save(this: *mut Self, mut _a0: *mut ::libc::c_void) -> i32 {
        return 0;
    }
    pub unsafe fn Clear(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
    ) -> bool {
        return true;
    }
    pub unsafe fn Is_Present(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
    ) -> bool {
        return false;
    }
    pub unsafe fn Get_Int(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut d: i32,
    ) -> i32 {
        return d;
    }
    pub unsafe fn Get_Bool(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut d: bool,
    ) -> bool {
        return d;
    }
    pub unsafe fn Get_Fixed(
        this: *mut Self,
        __return: *mut fixed,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        d: *mut fixed,
    ) {
        ConstructFromUnsafe::construct_from(__return, d);
        return;
    }
    pub unsafe fn Get_String(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut d: *const libc::c_char,
        mut b: *mut libc::c_char,
        mut n: i32,
    ) -> i32 {
        if (!(b).is_null()) && ((n) > (0)) {
            (unsafe {
                strncpy_34(
                    b,
                    if !(d).is_null() { d } else { c"".as_ptr() },
                    (((n) - (1)) as usize),
                )
            });
            (*b.offset(((n) - (1)) as isize)) = (0 as libc::c_char);
        }
        return 0;
    }
    pub unsafe fn Get_TextBlock(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *mut libc::c_char,
        mut _a2: i32,
    ) -> i32 {
        return 0;
    }
    pub unsafe fn Put_Int(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut _a2: i32,
        mut _a3: i32,
    ) -> bool {
        return true;
    }
    pub unsafe fn Put_Bool(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut _a2: bool,
    ) -> bool {
        return true;
    }
    pub unsafe fn Put_Fixed(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        _a2: *mut fixed,
    ) -> bool {
        return true;
    }
    pub unsafe fn Put_String(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut _a2: *const libc::c_char,
    ) -> bool {
        return true;
    }
    pub unsafe fn Put_TextBlock(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
    ) -> bool {
        return true;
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
impl CCINIClass {
    pub unsafe fn Load_1(this: *mut Self, mut _a0: *const libc::c_char) -> bool {
        return false;
    }
    pub unsafe fn Get_HousesType(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut d: HousesType,
    ) -> HousesType {
        return d;
    }
    pub unsafe fn Get_VQType(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut d: VQType,
    ) -> VQType {
        return d;
    }
    pub unsafe fn Get_ThemeType(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut d: ThemeType,
    ) -> ThemeType {
        return d;
    }
    pub unsafe fn Put_HousesType(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut _a2: HousesType,
    ) -> bool {
        return true;
    }
    pub unsafe fn Put_VQType(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut _a2: VQType,
    ) -> bool {
        return true;
    }
    pub unsafe fn Put_ThemeType(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut _a2: ThemeType,
    ) -> bool {
        return true;
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct RulesClass {
    pub ShroudRate: fixed,
    pub IsTGrowth: bool,
    pub IsTSpread: bool,
    pub MaxPlayers: i32,
    pub CrateMinimum: i32,
    pub CrateMaximum: i32,
    pub MaxIQ: i32,
    pub IsCompEasyBonus: bool,
}
impl RulesClass {
    pub unsafe fn General_2(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn Recharge_3(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn AI_4(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn Powerups_5(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn Land_Types_6(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn Themes_7(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn IQ_8(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn Objects_9(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn Difficulty_10(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn General_11(this: *mut Self, _a0: *mut INIClass) {}
    pub unsafe fn Recharge_12(this: *mut Self, _a0: *mut INIClass) {}
    pub unsafe fn AI_13(this: *mut Self, _a0: *mut INIClass) {}
    pub unsafe fn Powerups_14(this: *mut Self, _a0: *mut INIClass) {}
    pub unsafe fn Land_Types_15(this: *mut Self, _a0: *mut INIClass) {}
    pub unsafe fn Themes_16(this: *mut Self, _a0: *mut INIClass) {}
    pub unsafe fn IQ_17(this: *mut Self, _a0: *mut INIClass) {}
    pub unsafe fn Objects_18(this: *mut Self, _a0: *mut INIClass) {}
    pub unsafe fn Difficulty_19(this: *mut Self, _a0: *mut INIClass) {}
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        fixed::construct_1(&raw mut (*this).ShroudRate, 4);
        (&raw mut (*this).IsTGrowth).write(false);
        (&raw mut (*this).IsTSpread).write(false);
        (&raw mut (*this).MaxPlayers).write(8);
        (&raw mut (*this).CrateMinimum).write(0);
        (&raw mut (*this).CrateMaximum).write(0);
        (&raw mut (*this).MaxIQ).write(4);
        (&raw mut (*this).IsCompEasyBonus).write(false);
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
pub struct GraphicBufferClass {}
impl GraphicBufferClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: *mut ::libc::c_void,
    ) {
    }
    pub unsafe fn Clear(this: *mut Self) {}
    pub unsafe fn Blit(this: *mut Self, _a0: *mut GraphicBufferClass) {}
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_Data(this: *mut Self) -> *mut u8 {
        return std::ptr::null_mut();
    }
    pub unsafe fn Set_8(this: *mut Self, mut _a0: i32, mut _a1: i32) {}
    pub unsafe fn Set_9(this: *mut Self, mut _a0: i32, mut _a1: Option<unsafe fn()>) {}
    pub unsafe fn Print_10(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: i32,
    ) {
    }
    pub unsafe fn Print_11(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: i32,
        mut _a5: i32,
    ) {
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
pub struct KeyboardClass {}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {}
    pub unsafe fn Check(this: *mut Self) -> bool {
        return false;
    }
    pub unsafe fn To_ASCII(this: *mut Self, mut _a0: KeyNumType) -> i32 {
        return 0;
    }
}
pub unsafe fn Call_Back_50() {}
pub unsafe fn Prog_End_51(mut _a0: *const libc::c_char, mut _a1: bool) {}
pub unsafe fn Force_CD_Available_52(mut _a0: i32) -> bool {
    return true;
}
pub unsafe fn Emergency_Exit_53(mut _a0: i32) -> bool {
    return false;
}
pub unsafe fn String_Pixel_Width_61(mut _a0: *const libc::c_char) -> i32 {
    return 0;
}
pub unsafe fn Char_Pixel_Width_62(mut _a0: libc::c_char) -> i32 {
    return 0;
}
pub unsafe fn GlyphX_Debug_Print_63(mut _a0: *const libc::c_char) {}
pub unsafe fn GlyphX_Debug_Print_64(_a0: *mut CCFileClass) {}
pub unsafe fn Format_Window_String_65(
    mut _a0: *mut libc::c_char,
    mut _a1: i32,
    mut _a2: i32,
    mut _a3: i32,
) {
}
pub unsafe fn Format_Window_String_66(mut _a0: *mut libc::c_char) {}
pub unsafe fn Set_Font_Palette_67() {}
pub unsafe fn Set_Font_Palette_68(_a0: *mut PaletteClass) {}
pub unsafe fn Set_Font_Palette_69(mut _a0: i32) {}
pub unsafe fn Set_Font_Palette_70(mut _a0: *mut u8) {}
pub unsafe fn Map_Selection_71() -> *const libc::c_char {
    return c"".as_ptr();
}
pub unsafe fn Load_Title_Screen_72() {}
pub unsafe fn Load_Title_Screen_73(
    mut _a0: *const libc::c_char,
    mut _a1: *mut GraphicBufferClass,
    mut _a2: *mut u8,
) {
}
pub unsafe fn Distance_75(mut a: i32, mut b: i32) -> i32 {
    return if ((a) > (b)) {
        ((a) - (b))
    } else {
        ((b) - (a))
    };
}
pub unsafe fn Is_Speaking_76() -> bool {
    return false;
}
pub unsafe fn Speak_77(mut _a0: VoxType) {}
pub unsafe fn Set_Logic_Page_78() {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SurfacesRec {
    pub SurfacesRestored: bool,
}
impl DefaultConstructibleUnsafe for SurfacesRec {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SurfacesRestored).write(false);
    }
}
impl Default for SurfacesRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SurfacesRec = <SurfacesRec>::zero_init();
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
pub struct ScoreRec {}
impl ScoreRec {
    pub unsafe fn Init(this: *mut Self) {}
    pub unsafe fn Presentation(this: *mut Self) {}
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
pub struct BaseRec {}
impl BaseRec {
    pub unsafe fn Init(this: *mut Self) {}
    pub unsafe fn Read_INI(this: *mut Self, _a0: *mut CCINIClass) {}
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
pub struct LogicRec {}
impl LogicRec {
    pub unsafe fn Init(this: *mut Self) {}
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
pub struct CurrentObjectRec {}
impl CurrentObjectRec {
    pub unsafe fn Clear_All(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialRec {
    pub IsTGrowth: bool,
    pub IsTSpread: bool,
    pub IsCaptureTheFlag: bool,
}
impl DefaultConstructibleUnsafe for SpecialRec {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsTGrowth).write(false);
        (&raw mut (*this).IsTSpread).write(false);
        (&raw mut (*this).IsCaptureTheFlag).write(false);
    }
}
impl Default for SpecialRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialRec = <SpecialRec>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn _stricmp_86(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    return libc::strcasecmp(
        if !(a).is_null() { a } else { c"".as_ptr() },
        if !(b).is_null() { b } else { c"".as_ptr() },
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub CNC_UnlimboCalls: i32,
    pub CNC_LastUnlimboCoord: u32,
    pub IsInLimbo: bool,
    pub Strength: i32,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Unlimbo(this: *mut Self, mut c: u32, mut _a1: DirType) -> bool {
        (*this).CNC_UnlimboCalls.postfix_inc();
        (*this).CNC_LastUnlimboCoord = c;
        return false;
    }
    pub unsafe fn Init() {}
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CNC_UnlimboCalls).write(0);
        (&raw mut (*this).CNC_LastUnlimboCoord).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(false);
        (&raw mut (*this).Strength).write(0);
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
pub struct TechnoClass {}
impl TechnoClass {
    pub unsafe fn Set_Mission_1(this: *mut Self, mut _a0: MissionType) {}
    pub unsafe fn Set_Mission_2(this: *mut Self) {}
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
pub struct HouseTypeClassRef {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass_ControlRec {
    pub TechLevel: i32,
    pub InitialCredits: i32,
}
impl DefaultConstructibleUnsafe for HouseClass_ControlRec {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TechLevel).write(0);
        (&raw mut (*this).InitialCredits).write(0);
    }
}
impl Default for HouseClass_ControlRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass_ControlRec = <HouseClass_ControlRec>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct HouseClass {
    pub ActLike: HousesType,
    pub Credits: i32,
    pub Class: *mut HouseTypeClassRef,
    pub CostBias: fixed,
    pub IniName: [libc::c_char; 32],
    pub LastHandicap: i32,
    pub IsHuman: bool,
    pub IsPlayerControl: bool,
    pub Blockage: i32,
    pub StartLocationOverride: i32,
    pub Tiberium: i32,
    pub FlagHome: i32,
    pub Control: HouseClass_ControlRec,
    pub Capacity: i32,
    pub FlagLocation: i32,
    pub IsActive: bool,
    pub IsStarted: bool,
    pub IQ: i32,
    pub IsDefeated: bool,
    pub Center: u32,
}
impl HouseClass {
    pub unsafe fn Assign_Handicap(this: *mut Self, mut d: DiffType) {
        (*this).LastHandicap = (d as i32);
    }
    pub unsafe fn Available_Money(this: *mut Self) -> i32 {
        return (*this).Credits;
    }
    pub unsafe fn As_Pointer(mut _a0: HousesType) -> *mut HouseClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut h_87))
            as *mut HouseClass);
    }
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
    pub unsafe fn Make_Ally_7(this: *mut Self, mut _a0: *mut HouseClass) {}
    pub unsafe fn Make_Ally_8(this: *mut Self, mut _a0: HousesType) {}
    pub unsafe fn Clobber_All(this: *mut Self) {}
    pub unsafe fn Flag_Attach(this: *mut Self, mut _a0: *mut ObjectClass, mut _a1: bool) {}
    pub unsafe fn Init_Data_11(
        this: *mut Self,
        mut _a0: PlayerColorType,
        mut _a1: HousesType,
        mut _a2: i32,
    ) {
    }
    pub unsafe fn Init_Data_12(this: *mut Self, mut _a0: PlayerColorType, mut _a1: HousesType) {}
    pub unsafe fn Update_Buildables(this: *mut Self) {}
    pub unsafe fn Is_Dead(this: *mut Self) -> bool {
        return false;
    }
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActLike).write(HousesType_HOUSE_GREECE);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        fixed::construct_1(&raw mut (*this).CostBias, 1);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).LastHandicap).write(-1_i32);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).IsPlayerControl).write(false);
        (&raw mut (*this).Blockage).write(0);
        (&raw mut (*this).StartLocationOverride).write(0);
        (&raw mut (*this).Tiberium).write(0);
        (&raw mut (*this).FlagHome).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Control);
        (&raw mut (*this).Capacity).write(0_i32);
        (&raw mut (*this).FlagLocation).write(0_i32);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).IsStarted).write(false);
        (&raw mut (*this).IQ).write(0);
        (&raw mut (*this).IsDefeated).write(false);
        (&raw mut (*this).Center).write(0_u32);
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
static mut h_87: std::cell::LazyCell<HouseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: HouseClass = <HouseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub_BuildingClass_ptr_ {
    pub items: [*mut BuildingClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl DefaultConstructibleUnsafe for HeapStub_BuildingClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write([std::ptr::null_mut(); 2048]);
        (&raw mut (*this).count).write(0);
        (&raw mut (*this).length).write(2048);
    }
}
impl Default for HeapStub_BuildingClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_BuildingClass_ptr_ =
                    <HeapStub_BuildingClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub_UnitClass_ptr_ {
    pub items: [*mut UnitClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl DefaultConstructibleUnsafe for HeapStub_UnitClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write([std::ptr::null_mut(); 2048]);
        (&raw mut (*this).count).write(0);
        (&raw mut (*this).length).write(2048);
    }
}
impl Default for HeapStub_UnitClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_UnitClass_ptr_ = <HeapStub_UnitClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub_InfantryClass_ptr_ {
    pub items: [*mut InfantryClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl DefaultConstructibleUnsafe for HeapStub_InfantryClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write([std::ptr::null_mut(); 2048]);
        (&raw mut (*this).count).write(0);
        (&raw mut (*this).length).write(2048);
    }
}
impl Default for HeapStub_InfantryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_InfantryClass_ptr_ =
                    <HeapStub_InfantryClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub_VesselClass_ptr_ {
    pub items: [*mut VesselClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl DefaultConstructibleUnsafe for HeapStub_VesselClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write([std::ptr::null_mut(); 2048]);
        (&raw mut (*this).count).write(0);
        (&raw mut (*this).length).write(2048);
    }
}
impl Default for HeapStub_VesselClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_VesselClass_ptr_ = <HeapStub_VesselClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub_AircraftClass_ptr_ {
    pub items: [*mut AircraftClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl DefaultConstructibleUnsafe for HeapStub_AircraftClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write([std::ptr::null_mut(); 2048]);
        (&raw mut (*this).count).write(0);
        (&raw mut (*this).length).write(2048);
    }
}
impl Default for HeapStub_AircraftClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_AircraftClass_ptr_ =
                    <HeapStub_AircraftClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub_HouseClass_ptr_ {
    pub items: [*mut HouseClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl DefaultConstructibleUnsafe for HeapStub_HouseClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write([std::ptr::null_mut(); 2048]);
        (&raw mut (*this).count).write(0);
        (&raw mut (*this).length).write(2048);
    }
}
impl Default for HeapStub_HouseClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_HouseClass_ptr_ = <HeapStub_HouseClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub_TriggerTypeClass_ptr_ {
    pub items: [*mut TriggerTypeClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl DefaultConstructibleUnsafe for HeapStub_TriggerTypeClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write([std::ptr::null_mut(); 2048]);
        (&raw mut (*this).count).write(0);
        (&raw mut (*this).length).write(2048);
    }
}
impl Default for HeapStub_TriggerTypeClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_TriggerTypeClass_ptr_ =
                    <HeapStub_TriggerTypeClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub_InfantryTypeClass_ptr_ {
    pub items: [*mut InfantryTypeClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl DefaultConstructibleUnsafe for HeapStub_InfantryTypeClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write([std::ptr::null_mut(); 2048]);
        (&raw mut (*this).count).write(0);
        (&raw mut (*this).length).write(2048);
    }
}
impl Default for HeapStub_InfantryTypeClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_InfantryTypeClass_ptr_ =
                    <HeapStub_InfantryTypeClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub_SessionPlayerPtr_ptr_ {
    pub items: [*mut SessionPlayerPtr; 2048],
    pub count: i32,
    pub length: i32,
}
impl DefaultConstructibleUnsafe for HeapStub_SessionPlayerPtr_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write([std::ptr::null_mut(); 2048]);
        (&raw mut (*this).count).write(0);
        (&raw mut (*this).length).write(2048);
    }
}
impl Default for HeapStub_SessionPlayerPtr_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_SessionPlayerPtr_ptr_ =
                    <HeapStub_SessionPlayerPtr_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingTypeClass {
    pub House: HousesType,
    pub Cost: i32,
    pub Type: StructType,
    pub IsCaptureable: bool,
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut _a0: StructType) -> *mut BuildingTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut b_89));
    }
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_GREECE);
        (&raw mut (*this).Cost).write(0);
        (&raw mut (*this).Type).write(StructType_STRUCT_PILLBOX);
        (&raw mut (*this).IsCaptureable).write(false);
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
static mut b_89: std::cell::LazyCell<BuildingTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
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
pub struct BuildingClass_ControlRec {
    pub TechLevel: i32,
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
pub struct BuildingClass_TriggerPtr {
    pub P: *mut TriggerClass,
}
impl BuildingClass_TriggerPtr {
    pub unsafe fn Is_Valid(this: *mut Self) -> bool {
        return !(((*this).P).is_null());
    }
    pub unsafe fn operator_arrow(this: *mut Self) -> *mut TriggerClass {
        return (*this).P;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingClass {
    pub Class: *mut BuildingTypeClass,
    pub House: HousesType,
    pub IsHuman: bool,
    pub IsPlayerControl: bool,
    pub Blockage: i32,
    pub StartLocationOverride: i32,
    pub Tiberium: i32,
    pub FlagHome: i32,
    pub Control: BuildingClass_ControlRec,
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Trigger: BuildingClass_TriggerPtr,
}
impl BuildingClass {
    pub unsafe fn Update_Buildables(this: *mut Self) {}
    pub unsafe fn Init_Data_3(
        this: *mut Self,
        mut _a0: PlayerColorType,
        mut _a1: HousesType,
        mut _a2: i32,
    ) {
    }
    pub unsafe fn Init_Data_4(this: *mut Self, mut _a0: PlayerColorType, mut _a1: HousesType) {}
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
    pub unsafe fn Attach_Trigger(this: *mut Self, mut _a0: *mut TriggerClass) {}
    pub unsafe fn What_Am_I(this: *mut Self) -> i32 {
        return (RTTIType_RTTI_BUILDING as i32);
    }
    pub unsafe fn Unlimbo(this: *mut Self, mut _a0: u32, mut _a1: DirType) -> bool {
        return false;
    }
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).House).write(HousesType_HOUSE_GREECE);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).IsPlayerControl).write(false);
        (&raw mut (*this).Blockage).write(0_i32);
        (&raw mut (*this).StartLocationOverride).write(0_i32);
        (&raw mut (*this).Tiberium).write(0_i32);
        (&raw mut (*this).FlagHome).write(0_i32);
        (&raw mut (*this).Control).write(<BuildingClass_ControlRec>::default());
        (&raw mut (*this).IsInLimbo).write(false);
        (&raw mut (*this).Strength).write(0_i32);
        (&raw mut (*this).Trigger).write(<BuildingClass_TriggerPtr>::default());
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
pub struct UnitClass {}
impl UnitClass {
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
    pub unsafe fn construct_1(this: *mut Self, mut _a0: UnitType, mut _a1: *mut HouseClass) {}
    pub unsafe fn construct_2(this: *mut Self, mut _a0: UnitType, mut _a1: *mut HouseTypeClass) {}
    pub unsafe fn construct_3(this: *mut Self, mut _a0: UnitType, mut _a1: i32) {}
    pub unsafe fn construct_4(this: *mut Self, mut _a0: UnitType, mut _a1: HousesType) {}
    pub unsafe fn Init() {}
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
pub struct InfantryClass {
    pub Type: InfantryType,
}
impl InfantryClass {
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
    pub unsafe fn construct_1(this: *mut Self, mut _a0: InfantryType, mut _a1: *mut HouseClass) {
        (&raw mut (*this).Type).write((0 as libc::c_char));
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: InfantryType,
        mut _a1: *mut HouseTypeClass,
    ) {
        (&raw mut (*this).Type).write((0 as libc::c_char));
    }
    pub unsafe fn construct_3(this: *mut Self, mut _a0: InfantryType, mut _a1: HousesType) {
        (&raw mut (*this).Type).write((0 as libc::c_char));
    }
    pub unsafe fn Init() {}
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(InfantryType_INFANTRY_E1);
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
pub struct VesselClass {}
impl VesselClass {
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
}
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
pub struct AircraftClass {}
impl AircraftClass {
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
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
pub struct AnimClass {}
impl AnimClass {
    pub unsafe fn Init() {}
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
pub struct BulletClass {}
impl BulletClass {
    pub unsafe fn Init() {}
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
pub struct OverlayClass {}
impl OverlayClass {
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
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
pub struct SmudgeClass {}
impl SmudgeClass {
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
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
pub struct TerrainClass {}
impl TerrainClass {
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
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
pub struct TemplateClass {}
impl TemplateClass {
    pub unsafe fn Init() {}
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
pub struct TeamClass {}
impl TeamClass {
    pub unsafe fn Init() {}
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
pub struct FactoryClass {}
impl FactoryClass {
    pub unsafe fn Init() {}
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
pub struct GadgetClass {}
impl GadgetClass {
    pub unsafe fn Set_Color_Scheme(mut _a0: *mut RemapControlType) {}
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
pub struct SystemTimerClass {}
impl SystemTimerClass {
    pub unsafe fn Get(this: *mut Self) -> i32 {
        return 0;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryTypeClass {
    pub IsCivilian: bool,
    pub GraphicName: [libc::c_char; 8],
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut _a0: InfantryType) -> *mut InfantryTypeClass {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut x_90));
    }
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCivilian).write(false);
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 8]);
        (*this).GraphicName[(0) as usize] = (0 as libc::c_char);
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
static mut x_90: std::cell::LazyCell<InfantryTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct EventData {
    pub Value: i32,
    pub House: HousesType,
}
impl DefaultConstructibleUnsafe for EventData {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Value).write(0);
        (&raw mut (*this).House).write(HousesType_HOUSE_GREECE);
    }
}
impl Default for EventData {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventData = <EventData>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamMissionRec {
    pub Mission: TMissionType,
    pub Data: EventData,
}
impl DefaultConstructibleUnsafe for TeamMissionRec {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Mission).write(TMissionType_TMISSION_NONE);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Data);
    }
}
impl Default for TeamMissionRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMissionRec = <TeamMissionRec>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub NamePtr: *mut libc::c_char,
    pub MissionList: [TeamMissionRec; 16],
    pub MissionCount: i32,
}
impl TeamTypeClass {
    pub unsafe fn From_Name(mut _a0: *const libc::c_char) -> *mut TeamTypeClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NamePtr).write(std::ptr::null_mut());
        (&raw mut (*this).MissionList).write(std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TeamMissionRec = <TeamMissionRec>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).MissionCount).write(0);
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
pub struct WeaponTypeClass {
    pub Burst: i32,
}
impl WeaponTypeClass {
    pub unsafe fn From_Name(mut _a0: *const libc::c_char) -> *mut WeaponTypeClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Pointer_3(mut _a0: *mut WeaponTypeClass) -> *mut WeaponTypeClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Pointer_4(mut _a0: i32) -> *mut WeaponTypeClass {
        return std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for WeaponTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Burst).write(0);
    }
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TriggerListStub {}
impl TriggerListStub {
    pub unsafe fn Add(this: *mut Self, mut _a0: *mut TriggerClass) {}
    pub unsafe fn Clear(this: *mut Self) {}
}
pub unsafe fn Find_Or_Make_102(mut _a0: *mut TriggerTypeClass) -> *mut TriggerClass {
    return std::ptr::null_mut();
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(*mut BuildingClass , construct_1, value)]
#[cpp_from(*mut UnitClass , construct_2, value)]
#[cpp_from(*mut InfantryClass , construct_3, value)]
#[cpp_from(*mut VesselClass , construct_4, value)]
pub struct CarryoverClass {}
impl CarryoverClass {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: *mut BuildingClass) {}
    pub unsafe fn construct_2(this: *mut Self, mut _a0: *mut UnitClass) {}
    pub unsafe fn construct_3(this: *mut Self, mut _a0: *mut InfantryClass) {}
    pub unsafe fn construct_4(this: *mut Self, mut _a0: *mut VesselClass) {}
    pub unsafe fn Get_Next(this: *mut Self) -> *mut CarryoverClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Remove(this: *mut Self) {}
    pub unsafe fn Add_Tail(this: *mut Self, _a0: *mut CarryoverClass) {}
    pub unsafe fn operator_new(mut n: usize) -> *mut ::libc::c_void {
        return libcc2rs::malloc_unsafe(n);
    }
    pub unsafe fn Create(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PlayerRec {
    pub Color: i32,
    pub Name: [libc::c_char; 12],
    pub House: HousesType,
    pub ID: i32,
}
impl DefaultConstructibleUnsafe for PlayerRec {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Color).write(0);
        (&raw mut (*this).Name).write([(0 as libc::c_char); 12]);
        (&raw mut (*this).House).write(HousesType_HOUSE_GREECE);
        (&raw mut (*this).ID).write(0);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for PlayerRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerRec = <PlayerRec>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionPlayerPtr {
    pub Player: PlayerRec,
    pub Name: [libc::c_char; 12],
}
impl DefaultConstructibleUnsafe for SessionPlayerPtr {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Player);
        (&raw mut (*this).Name).write([(0 as libc::c_char); 12]);
        (*this).Player.Color = 0;
        (*this).Name[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for SessionPlayerPtr {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionPlayerPtr = <SessionPlayerPtr>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionOptionsRec {
    pub AIPlayers: i32,
    pub UnitCount: i32,
    pub Goodies: bool,
    pub Credits: i32,
    pub BuiltBase: i32,
    pub Bases: i32,
}
impl DefaultConstructibleUnsafe for SessionOptionsRec {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).AIPlayers).write(0);
        (&raw mut (*this).UnitCount).write(0);
        (&raw mut (*this).Goodies).write(false);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).BuiltBase).write(0);
        (&raw mut (*this).Bases).write(0);
    }
}
impl Default for SessionOptionsRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionOptionsRec = <SessionOptionsRec>::zero_init();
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
pub struct MessagesRec {}
impl MessagesRec {
    pub unsafe fn Reset(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass2 {
    pub Type: GameType,
    pub Play: bool,
    pub GamesPlayed: i32,
    pub CurGame: i32,
    pub GameName: [libc::c_char; 12],
    pub ScenarioIsOfficial: bool,
    pub MaxPlayers: i32,
    pub NumPlayers: i32,
    pub Players: HeapStub_SessionPlayerPtr_ptr_,
    pub Options: SessionOptionsRec,
    pub Messages: MessagesRec,
}
impl DefaultConstructibleUnsafe for SessionClass2 {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
        (&raw mut (*this).Play).write(false);
        (&raw mut (*this).GamesPlayed).write(0);
        (&raw mut (*this).CurGame).write(0);
        (&raw mut (*this).GameName).write([(0 as libc::c_char); 12]);
        (&raw mut (*this).ScenarioIsOfficial).write(false);
        (&raw mut (*this).MaxPlayers).write(0);
        (&raw mut (*this).NumPlayers).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Players);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Options);
        (&raw mut (*this).Messages).write(<MessagesRec>::default());
        (*this).GameName[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for SessionClass2 {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass2 = <SessionClass2>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TextButtonClass {
    pub X: i32,
    pub Width: i32,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: *const libc::c_char,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: *const libc::c_char,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: i32,
        mut _a5: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
    }
    pub unsafe fn construct_3(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: *const libc::c_char,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: i32,
        mut _a5: i32,
        mut _a6: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
    }
    pub unsafe fn construct_4(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: *const libc::c_char,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: i32,
        mut _a5: i32,
        mut _a6: i32,
        mut _a7: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
    }
    pub unsafe fn Add(this: *mut Self, _a0: *mut TextButtonClass) {}
    pub unsafe fn Draw_All(this: *mut Self) {}
    pub unsafe fn Input(this: *mut Self) -> KeyNumType {
        return KeyNumType_KN_NONE;
    }
    pub unsafe fn Turn_On(this: *mut Self) {}
    pub unsafe fn Turn_Off(this: *mut Self) {}
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {}
    pub unsafe fn Is_Disabled(this: *mut Self) -> bool {
        return false;
    }
}
impl DefaultConstructibleUnsafe for TextButtonClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
    }
}
impl Default for TextButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TextButtonClass = <TextButtonClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn Fancy_Text_Print_104(
    mut _a0: i32,
    mut _a1: i32,
    mut _a2: i32,
    mut _a3: *mut RemapControlType,
    mut _a4: i32,
    mut _a5: i32,
) {
}
pub unsafe fn Fancy_Text_Print_105(
    mut _a0: *const libc::c_char,
    mut _a1: i32,
    mut _a2: i32,
    mut _a3: *mut RemapControlType,
    mut _a4: i32,
    mut _a5: i32,
) {
}
pub unsafe fn operator_post_inc_106(h: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut o: HousesType = (*h);
    (*h) = ((((*h) as i32) + (1)) as HousesType);
    return o;
}
pub unsafe fn operator_inc_107(h: *mut HousesType) -> HousesType {
    (*h) = ((((*h) as i32) + (1)) as HousesType);
    return (*h);
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
pub struct FrameTimerClass {
    pub Value: i32,
}
impl FrameTimerClass {
    pub unsafe fn construct_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).Value).write(v);
    }
}
impl DefaultConstructibleUnsafe for FrameTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Value).write(0);
    }
}
impl Default for FrameTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FrameTimerClass = <FrameTimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct TTimerClass_FrameTimerClass_ {
    pub Value: i32,
}
impl TTimerClass_FrameTimerClass_ {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub Value: i32,
    pub Duration: i32,
}
impl CDTimerClass_FrameTimerClass_ {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RandomClass {
    pub Seed: u32,
}
impl DefaultConstructibleUnsafe for RandomClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Seed).write(0_u32);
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
pub struct PaletteClass {}
impl PaletteClass {
    pub unsafe fn Set_1(this: *mut Self) {}
    pub unsafe fn Set_2(this: *mut Self, mut _a0: i32, mut _a1: Option<unsafe fn()>) {}
    pub unsafe fn Get_Data(this: *mut Self) -> *mut u8 {
        return std::ptr::null_mut();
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
pub struct RemapControlType {
    pub R: u8,
    pub G: u8,
    pub B: u8,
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
pub struct OptionsClass {}
impl OptionsClass {
    pub unsafe fn Get_Saturation(this: *mut Self, __return: *mut fixed) {
        __return.write({
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_5(&raw mut __v, 1, 1);
            __v
        });
        return;
    }
    pub unsafe fn Get_Brightness(this: *mut Self, __return: *mut fixed) {
        __return.write({
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_5(&raw mut __v, 1, 1);
            __v
        });
        return;
    }
    pub unsafe fn Get_Tint(this: *mut Self, __return: *mut fixed) {
        __return.write({
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_5(&raw mut __v, 0, 1);
            __v
        });
        return;
    }
    pub unsafe fn Get_Contrast(this: *mut Self, __return: *mut fixed) {
        __return.write({
            let mut __v: fixed = <fixed>::zero_init();
            fixed::construct_5(&raw mut __v, 1, 1);
            __v
        });
        return;
    }
    pub unsafe fn Adjust_Palette(
        this: *mut Self,
        _a0: *mut PaletteClass,
        _a1: *mut PaletteClass,
        _a2: *mut fixed,
        _a3: *mut fixed,
        _a4: *mut fixed,
        _a5: *mut fixed,
    ) {
    }
    pub unsafe fn Set(this: *mut Self) {}
    pub unsafe fn Normalize_Volume_7(this: *mut Self, mut v: i32) -> i32 {
        return v;
    }
    pub unsafe fn Normalize_Volume_8(this: *mut Self, _a0: *mut fixed) -> i32 {
        return 0;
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
pub struct ThemeClass {}
impl ThemeClass {
    pub unsafe fn Stop(this: *mut Self) {}
    pub unsafe fn Queue_Song(this: *mut Self, mut _a0: ThemeType) {}
    pub unsafe fn Is_Playing(this: *mut Self) -> bool {
        return false;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub IsVisible: bool,
    pub IsMapped: bool,
    pub IsWaypoint: i32,
}
impl CellClass {
    pub unsafe fn Cell_Techno(this: *mut Self) -> *mut TechnoClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Override_Land_Type(this: *mut Self, mut _a0: LandType) {}
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsVisible).write(false);
        (&raw mut (*this).IsMapped).write(false);
        (&raw mut (*this).IsWaypoint).write(0);
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = <CellClass>::zero_init();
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
pub struct SidebarClass {}
impl SidebarClass {
    pub unsafe fn Refresh(this: *mut Self) {}
    pub unsafe fn Add_Building(this: *mut Self) {}
    pub unsafe fn Activate(this: *mut Self, mut _a0: i32) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TacPixelX: i32,
    pub TacLeptonWidth: i32,
    pub cells: [CellClass; 65536],
}
impl MapClass {
    pub unsafe fn In_Radar(this: *mut Self, mut _a0: i16) -> bool {
        return true;
    }
    pub unsafe fn Render(this: *mut Self) {}
    pub unsafe fn Set_Default_Mouse(this: *mut Self, mut _a0: MouseType) {}
    pub unsafe fn Set_View_Dimensions(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
    ) {
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut _a0: bool) {}
    pub unsafe fn Zone_Reset(this: *mut Self, mut _a0: i32) {}
    pub unsafe fn Intact_Bridge_Count(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Overpass(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Read_INI(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn Read_Binary_11(this: *mut Self, _a0: *mut CCFileClass, mut _a1: *mut i32) {}
    pub unsafe fn Read_Binary_12(this: *mut Self, mut _a0: *mut ::libc::c_void, mut _a1: *mut i32) {
    }
    pub unsafe fn Write_INI(this: *mut Self, _a0: *mut CCINIClass) {}
    pub unsafe fn Place_Random_Crate(this: *mut Self) {}
    pub unsafe fn Nearby_Location_15(
        this: *mut Self,
        mut _a0: i16,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: SpeedType,
        mut _a4: i32,
    ) -> i16 {
    }
    pub unsafe fn Nearby_Location_16(this: *mut Self, mut _a0: i16, mut _a1: SpeedType) -> i16 {
        return 0_i16;
    }
    pub unsafe fn Init_Clear(this: *mut Self) {}
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut _a0: u32) {}
    pub unsafe fn All_To_Look(this: *mut Self, mut _a0: *mut HouseClass, mut _a1: bool) {}
    pub unsafe fn operator_index(this: *mut Self, mut c: i16) -> *mut CellClass {
        return &mut (*this).cells[(c as u16) as usize];
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(128);
        (&raw mut (*this).MapCellHeight).write(128);
        (&raw mut (*this).TacPixelX).write(0_i32);
        (&raw mut (*this).TacLeptonWidth).write(0_i32);
        (&raw mut (*this).cells).write(std::array::from_fn::<_, 65536, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[cpp_from(libc::c_char, construct, value)]
pub struct HouseTypeClass {
    pub Prefix: libc::c_char,
    pub ArmorBias: fixed,
    pub ROFBias: fixed,
}
impl HouseTypeClass {
    pub unsafe fn construct(this: *mut Self, mut p: libc::c_char) {
        (&raw mut (*this).Prefix).write(p);
        fixed::construct_1(&raw mut (*this).ArmorBias, 1);
        fixed::construct_1(&raw mut (*this).ROFBias, 1);
    }
    pub unsafe fn As_Reference(mut h: HousesType) -> *mut HouseTypeClass {
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut tbl_108))[(0) as usize].Prefix != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut tbl_108))
                [((HousesType_HOUSE_SPAIN as i32) + (1)) as usize]
                .Prefix = ('S' as libc::c_char);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut tbl_108))
                [((HousesType_HOUSE_GREECE as i32) + (1)) as usize]
                .Prefix = ('G' as libc::c_char);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut tbl_108))
                [((HousesType_HOUSE_USSR as i32) + (1)) as usize]
                .Prefix = ('U' as libc::c_char);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut tbl_108))
                [((HousesType_HOUSE_JP as i32) + (1)) as usize]
                .Prefix = ('J' as libc::c_char);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut tbl_108))
                [((HousesType_HOUSE_MULTI1 as i32) + (1)) as usize]
                .Prefix = ('M' as libc::c_char);
        }
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut tbl_108))
            [((h as i32) + (1)) as usize];
    }
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            HouseTypeClass::construct(this, (0 as libc::c_char));
        }
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                HouseTypeClass::construct(&raw mut __v, (0 as libc::c_char));
                __v
            }
        }
    }
}
static mut tbl_108: std::cell::LazyCell<[HouseTypeClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(&raw mut __v, (0 as libc::c_char));
            __v
        })
    });
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: *const libc::c_char) {}
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return false;
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
impl CCINIClass {
    pub unsafe fn Load_2(this: *mut Self, _a0: *const CCFileClass) -> bool {
        return false;
    }
}
impl INIClass {
    pub unsafe fn Load_3(this: *mut Self, _a0: *const CCFileClass) -> bool {
        return false;
    }
}
impl INIClass {
    pub unsafe fn Load_4(this: *mut Self, _a0: *const CCFileClass, mut _a1: bool) -> bool {
        return false;
    }
}
impl CCINIClass {
    pub unsafe fn Load_3(this: *mut Self, _a0: *const CCFileClass, mut _a1: bool) -> bool {
        return false;
    }
}
pub type TEventType = libc::c_char;
pub const TEventType_TEVENT_NONE: TEventType = -1;
pub const TEventType_TEVENT_GLOBAL_SET: TEventType = 0;
pub const TEventType_TEVENT_GLOBAL_CLEAR: TEventType = 1;
pub const TEventType_TEVENT_ALL_DESTROYED: TEventType = 2;
pub const TEventType_TEVENT_DESTROYED: TEventType = 3;
pub const TEventType_TEVENT_COUNT: TEventType = 4;
pub const TEventType_TEVENT_FIRST: TEventType = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerEventClass {
    pub Event: TEventType,
    pub Data: EventData,
}
impl TriggerEventClass {
    pub unsafe fn Reset_2(this: *mut Self, _a0: *mut TriggerEventClass) {}
    pub unsafe fn Reset_3(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for TriggerEventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Event).write(TEventType_TEVENT_NONE);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Data);
    }
}
impl Default for TriggerEventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerEventClass = <TriggerEventClass>::zero_init();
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
pub struct TriggerActionClass_TriggerRec {}
impl TriggerActionClass_TriggerRec {
    pub unsafe fn Set_Raw(this: *mut Self, mut _a0: i32) {}
    pub unsafe fn operator_assign_2(
        this: *mut Self,
        mut _a0: *mut TriggerTypeClass,
    ) -> *mut TriggerActionClass_TriggerRec {
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerActionClass {
    pub Action: TActionType,
    pub Data: EventData,
    pub Trigger: TriggerActionClass_TriggerRec,
}
impl DefaultConstructibleUnsafe for TriggerActionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Action).write(TActionType_TACTION_NONE);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Data);
        (&raw mut (*this).Trigger).write(<TriggerActionClass_TriggerRec>::default());
    }
}
impl Default for TriggerActionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerActionClass = <TriggerActionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_110 = u32;
pub const anon_110_VOLATILE: anon_110 = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeClass {
    pub Event1: TriggerEventClass,
    pub Event2: TriggerEventClass,
    pub Action1: TriggerActionClass,
    pub Action2: TriggerActionClass,
    pub House: HousesType,
    pub IsPersistant: bool,
    pub ActionControl: MPGameModeType,
    pub EventControl: MPGameModeType,
}
impl TriggerTypeClass {
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
    pub unsafe fn Attaches_To(this: *mut Self) -> i32 {
        return (AttachType_ATTACH_GENERAL as i32);
    }
    pub unsafe fn Init() {}
    pub unsafe fn From_Name(mut _a0: *const libc::c_char) -> *mut TriggerTypeClass {
        return std::ptr::null_mut();
    }
}
impl DefaultConstructibleUnsafe for TriggerTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Event1);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Event2);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Action1);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Action2);
        (&raw mut (*this).House).write(HousesType_HOUSE_GREECE);
        (&raw mut (*this).IsPersistant).write(false);
        (&raw mut (*this).ActionControl).write(MPGameModeType_MULTI_AND);
        (&raw mut (*this).EventControl).write(MPGameModeType_MULTI_AND);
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
pub struct TriggerClass {
    pub Class: *mut TriggerTypeClass,
    pub Event1: TriggerEventClass,
    pub Event2: TriggerEventClass,
}
impl TriggerClass {
    pub unsafe fn Init() {}
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Event1);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Event2);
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
pub struct TriggerHeap {
    pub items: [*mut TriggerClass; 1024],
    pub count: i32,
}
impl TriggerHeap {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).count;
    }
    pub unsafe fn Ptr(this: *mut Self, mut i: i32) -> *mut TriggerClass {
        return (*this).items[(i) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut _a0: *mut TriggerClass) {}
    pub unsafe fn Clear(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for TriggerHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).items).write([std::ptr::null_mut(); 1024]);
        (&raw mut (*this).count).write(0);
    }
}
impl Default for TriggerHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerHeap = <TriggerHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn operator_post_inc_119(f: *mut FacingType, mut _a1: i32) -> FacingType {
    let mut o: FacingType = (*f);
    (*f) = ((((*f) as i32) + (1)) as FacingType);
    return o;
}
pub unsafe fn Hide_Mouse_120() {}
pub unsafe fn Show_Mouse_121() {}
pub unsafe fn Get_Mouse_State_122() -> bool {
    return false;
}
pub unsafe fn Play_Movie_123(mut _a0: VQType) {}
pub unsafe fn Play_Movie_124(mut _a0: VQType, mut _a1: ThemeType) {}
pub unsafe fn Random_Pick_125(mut lo: i32, mut hi: i32) -> i32 {
    return lo;
}
pub unsafe fn Random_Pick_126(mut lo: FacingType, mut _a1: FacingType) -> FacingType {
    return lo;
}
pub unsafe fn operator_post_inc_127(n: *mut ScenarioVarEnum, mut _a1: i32) -> ScenarioVarEnum {
    let mut o: ScenarioVarEnum = (*n);
    (*n) = ((((*n) as i32) + (1)) as ScenarioVarEnum);
    return o;
}
pub unsafe fn Percent_Chance_128(mut _a0: i32) -> bool {
    return false;
}
pub unsafe fn Lepton_To_Pixel_134(mut v: i32) -> i32 {
    return v;
}
pub unsafe fn Multi_Score_Presentation_135() {}
pub unsafe fn Weapon_From_Name_136(mut _a0: *const libc::c_char) -> *mut WeaponTypeClass {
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
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut _a0: *const libc::c_char) -> *const ::libc::c_void {
        return std::ptr::null();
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
pub struct WWMessageBox {}
impl WWMessageBox {
    pub unsafe fn Process_1(this: *mut Self, mut _a0: i32, mut _a1: i32, mut _a2: i32) -> bool {
        return false;
    }
    pub unsafe fn Process_2(this: *mut Self, mut _a0: i32, mut _a1: i32) -> bool {
        return false;
    }
}
pub unsafe fn Set_Logic_Page_137(_a0: *mut GraphicBufferClass) {}
pub unsafe fn Play_Sample_138(mut _a0: *const ::libc::c_void, mut _a1: i32, mut _a2: i32) {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct ScenarioClass {
    pub RandomNumber: RandomClass,
    pub Difficulty: DiffType,
    pub CDifficulty: DiffType,
    pub Timer: TTimerClass_FrameTimerClass_,
    pub Waypoint: [i16; 101],
    pub MissionTimer: CDTimerClass_FrameTimerClass_,
    pub ShroudTimer: CDTimerClass_FrameTimerClass_,
    pub Scenario: i32,
    pub Theater: TheaterType,
    pub ScenarioName: [libc::c_char; 512],
    pub Description: [libc::c_char; 44],
    pub IntroMovie: VQType,
    pub BriefMovie: VQType,
    pub WinMovie: VQType,
    pub WinMovie2: VQType,
    pub WinMovie3: VQType,
    pub WinMovie4: VQType,
    pub LoseMovie: VQType,
    pub ActionMovie: VQType,
    pub BriefingText: [libc::c_char; 1024],
    pub TransitTheme: ThemeType,
    pub PlayerHouse: HousesType,
    pub CarryOverPercent: fixed,
    pub CarryOverMoney: i32,
    pub CarryOverCap: i32,
    pub Percent: i32,
    pub GlobalFlags: [bool; 30],
    pub Views: [i16; 4],
    pub BridgeCount: i32,
    pub CarryOverTimer: i32,
    pub IsBridgeChanged: u32,
    pub IsGlobalChanged: u32,
    pub IsToCarryOver: u32,
    pub IsToInherit: u32,
    pub IsTanyaEvac: u32,
    pub IsFadingBW: u32,
    pub IsFadingColor: u32,
    pub IsEndOfGame: u32,
    pub IsInheritTimer: u32,
    pub IsNoSpyPlane: u32,
    pub IsSkipScore: u32,
    pub IsOneTimeOnly: u32,
    pub IsNoMapSel: u32,
    pub IsTruckCrate: u32,
    pub IsMoneyTiberium: u32,
    pub FadeTimer: CDTimerClass_FrameTimerClass_,
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            ScenarioClass {
                RandomNumber: <RandomClass>::default(),
                Difficulty: 0_u8,
                CDifficulty: 0_u8,
                Timer: <TTimerClass_FrameTimerClass_>::default(),
                Waypoint: [0_i16; 101],
                MissionTimer: <CDTimerClass_FrameTimerClass_>::default(),
                ShroudTimer: <CDTimerClass_FrameTimerClass_>::default(),
                Scenario: 0_i32,
                Theater: (0 as libc::c_char),
                ScenarioName: [(0 as libc::c_char); 512],
                Description: [(0 as libc::c_char); 44],
                IntroMovie: 0_i32,
                BriefMovie: 0_i32,
                WinMovie: 0_i32,
                WinMovie2: 0_i32,
                WinMovie3: 0_i32,
                WinMovie4: 0_i32,
                LoseMovie: 0_i32,
                ActionMovie: 0_i32,
                BriefingText: [(0 as libc::c_char); 1024],
                TransitTheme: (0 as libc::c_char),
                PlayerHouse: (0 as libc::c_char),
                CarryOverPercent: <fixed>::default(),
                CarryOverMoney: 0_i32,
                CarryOverCap: 0_i32,
                Percent: 0_i32,
                GlobalFlags: [false; 30],
                Views: [0_i16; 4],
                BridgeCount: 0_i32,
                CarryOverTimer: 0_i32,
                IsBridgeChanged: 0_u32,
                IsGlobalChanged: 0_u32,
                IsToCarryOver: 0_u32,
                IsToInherit: 0_u32,
                IsTanyaEvac: 0_u32,
                IsFadingBW: 0_u32,
                IsFadingColor: 0_u32,
                IsEndOfGame: 0_u32,
                IsInheritTimer: 0_u32,
                IsNoSpyPlane: 0_u32,
                IsSkipScore: 0_u32,
                IsOneTimeOnly: 0_u32,
                IsNoMapSel: 0_u32,
                IsTruckCrate: 0_u32,
                IsMoneyTiberium: 0_u32,
                FadeTimer: <CDTimerClass_FrameTimerClass_>::default(),
            }
        }
    }
}
pub static mut OriginalPalette_112: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
pub static mut GamePalette_113: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
pub static mut Options_114: std::cell::LazyCell<OptionsClass> =
    std::cell::LazyCell::new(|| unsafe { <OptionsClass>::default() });
pub static mut Theme_115: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub static mut Session_116: std::cell::LazyCell<SessionClass2> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SessionClass2 = <SessionClass2>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Map_117: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut ColorRemaps_118: std::cell::LazyCell<[RemapControlType; 32]> =
    std::cell::LazyCell::new(|| unsafe { [<RemapControlType>::default(); 32] });
pub static mut Triggers_111: std::cell::LazyCell<TriggerHeap> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TriggerHeap = <TriggerHeap>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Sidebar_109: std::cell::LazyCell<SidebarClass> =
    std::cell::LazyCell::new(|| unsafe { <SidebarClass>::default() });
pub static mut RequiredCD_129: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut IsTanyaDead_130: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SaveTanya_131: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ScenarioInit_132: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut PreserveVQAScreen_141: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SpawnedFromWChat_142: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut UseGlyphXStartLocations_143: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Display_Briefing_Text_GlyphX_144() {}
pub unsafe fn GlyphX_Assign_Houses_145() {}
pub unsafe fn Text_String_146(mut _a0: i32) -> *mut libc::c_char {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut buf_147))[(0) as usize] = (0 as libc::c_char);
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut buf_147)).as_mut_ptr();
}
static mut buf_147: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 2] });
pub static mut Scen_40: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut RuleINI_42: std::cell::LazyCell<CCINIClass> =
    std::cell::LazyCell::new(|| unsafe { <CCINIClass>::default() });
pub static mut Rule_43: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesClass = <RulesClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut VisiblePage_44: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_45: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenPage_46: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_47: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut BlackPalette_48: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Keyboard_49: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GameActive_55: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut FontHeight_56: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut FontYSpacing_57: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut CountDownTimer_58: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ScenarioCRC_59: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut VQName_60: std::cell::LazyCell<[*mut libc::c_char; 256]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 256] });
pub static mut PlayerPtr_88: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Buildings_91: std::cell::LazyCell<HeapStub_BuildingClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub_BuildingClass_ptr_ = <HeapStub_BuildingClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Units_92: std::cell::LazyCell<HeapStub_UnitClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub_UnitClass_ptr_ = <HeapStub_UnitClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Infantry_93: std::cell::LazyCell<HeapStub_InfantryClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub_InfantryClass_ptr_ = <HeapStub_InfantryClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Vessels_94: std::cell::LazyCell<HeapStub_VesselClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub_VesselClass_ptr_ = <HeapStub_VesselClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Aircraft_95: std::cell::LazyCell<HeapStub_AircraftClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub_AircraftClass_ptr_ = <HeapStub_AircraftClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Houses_96: std::cell::LazyCell<HeapStub_HouseClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub_HouseClass_ptr_ = <HeapStub_HouseClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TriggerTypes_97: std::cell::LazyCell<HeapStub_TriggerTypeClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub_TriggerTypeClass_ptr_ =
                <HeapStub_TriggerTypeClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut InfantryTypes_98: std::cell::LazyCell<HeapStub_InfantryTypeClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HeapStub_InfantryTypeClass_ptr_ =
                <HeapStub_InfantryTypeClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MapTriggers_99: std::cell::LazyCell<TriggerListStub> =
    std::cell::LazyCell::new(|| unsafe { <TriggerListStub>::default() });
pub static mut LogicTriggers_100: std::cell::LazyCell<TriggerListStub> =
    std::cell::LazyCell::new(|| unsafe { <TriggerListStub>::default() });
pub static mut HouseTriggers_101: std::cell::LazyCell<[TriggerListStub; 32]> =
    std::cell::LazyCell::new(|| unsafe { [<TriggerListStub>::default(); 32] });
pub static mut Carryover_103: std::cell::LazyCell<*mut CarryoverClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut AllSurfaces_79: std::cell::LazyCell<SurfacesRec> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SurfacesRec = <SurfacesRec>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Score_80: std::cell::LazyCell<ScoreRec> =
    std::cell::LazyCell::new(|| unsafe { <ScoreRec>::default() });
pub static mut Base_81: std::cell::LazyCell<BaseRec> =
    std::cell::LazyCell::new(|| unsafe { <BaseRec>::default() });
pub static mut Logic_82: std::cell::LazyCell<LogicRec> =
    std::cell::LazyCell::new(|| unsafe { <LogicRec>::default() });
pub static mut CurrentObject_83: std::cell::LazyCell<CurrentObjectRec> =
    std::cell::LazyCell::new(|| unsafe { <CurrentObjectRec>::default() });
pub static mut Special_84: std::cell::LazyCell<SpecialRec> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SpecialRec = <SpecialRec>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Debug_Map_85: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _ShapeBuffer_139: std::cell::LazyCell<[libc::c_char; 2048]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 2048] });
pub static mut BuildLevel_140: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut RunningAsDLL_54: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut NewINIFormat_74: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl HeapStub_BuildingClass_ptr_ {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).count;
    }
    pub unsafe fn Ptr(this: *mut Self, mut i: i32) -> *mut BuildingClass {
        return (*this).items[(i) as usize];
    }
}
impl HeapStub_UnitClass_ptr_ {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).count;
    }
    pub unsafe fn Length(this: *mut Self) -> i32 {
        return (*this).length;
    }
    pub unsafe fn Ptr(this: *mut Self, mut i: i32) -> *mut UnitClass {
        return (*this).items[(i) as usize];
    }
}
impl HeapStub_InfantryClass_ptr_ {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).count;
    }
    pub unsafe fn Length(this: *mut Self) -> i32 {
        return (*this).length;
    }
    pub unsafe fn Ptr(this: *mut Self, mut i: i32) -> *mut InfantryClass {
        return (*this).items[(i) as usize];
    }
}
impl HeapStub_VesselClass_ptr_ {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).count;
    }
    pub unsafe fn Ptr(this: *mut Self, mut i: i32) -> *mut VesselClass {
        return (*this).items[(i) as usize];
    }
}
impl HeapStub_HouseClass_ptr_ {
    pub unsafe fn Ptr(this: *mut Self, mut i: i32) -> *mut HouseClass {
        return (*this).items[(i) as usize];
    }
}
impl HeapStub_TriggerTypeClass_ptr_ {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).count;
    }
    pub unsafe fn Ptr(this: *mut Self, mut i: i32) -> *mut TriggerTypeClass {
        return (*this).items[(i) as usize];
    }
}
impl HeapStub_InfantryTypeClass_ptr_ {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).count;
    }
    pub unsafe fn Ptr(this: *mut Self, mut i: i32) -> *mut InfantryTypeClass {
        return (*this).items[(i) as usize];
    }
}
impl HeapStub_SessionPlayerPtr_ptr_ {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).count;
    }
    pub unsafe fn operator_index(this: *mut Self, mut i: i32) -> *mut SessionPlayerPtr {
        return (*this).items[(i) as usize];
    }
}
impl TTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).Value).write(v);
    }
    pub unsafe fn operator_assign_3(
        this: *mut Self,
        mut v: i32,
    ) -> *mut TTimerClass_FrameTimerClass_ {
        (*this).Value = v;
        return &mut (*this);
    }
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).Value).write(v);
        (&raw mut (*this).Duration).write(0);
    }
    pub unsafe fn operator_assign_3(
        this: *mut Self,
        mut v: i32,
    ) -> *mut CDTimerClass_FrameTimerClass_ {
        (*this).Value = v;
        return &mut (*this);
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).Value;
    }
    pub unsafe fn operator_eq(this: *const Self, mut v: i32) -> bool {
        return (((*this).Value) == (v));
    }
    pub unsafe fn Start(this: *mut Self) {
        (*this).Value = (*this).Duration;
    }
    pub unsafe fn Stop(this: *mut Self) {
        (*this).Value = 0;
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(i32, to_i32)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub Value: i32,
    pub Duration: i32,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn operator_assign_3(
        this: *mut Self,
        mut v: i32,
    ) -> *mut CDTimerClass_SystemTimerClass_ {
        (*this).Value = v;
        return &mut (*this);
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).Value;
    }
}
impl DefaultConstructibleUnsafe for CDTimerClass_SystemTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Value).write(0);
        (&raw mut (*this).Duration).write(0);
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
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).RandomNumber);
        (&raw mut (*this).Difficulty).write(DiffType_DIFF_NORMAL);
        (&raw mut (*this).CDifficulty).write(DiffType_DIFF_NORMAL);
        TTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0);
        (&raw mut (*this).Waypoint).write([0_i16; 101]);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).MissionTimer, 0);
        CDTimerClass_FrameTimerClass_::construct_1(
            &raw mut (*this).ShroudTimer,
            (unsafe {
                operator_mul_1(
                    ((15) * (60)),
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).ShroudRate,
                )
            }),
        );
        (&raw mut (*this).Scenario).write(1);
        (&raw mut (*this).Theater).write(TheaterType_THEATER_TEMPERATE);
        (&raw mut (*this).ScenarioName).write([(0 as libc::c_char); 512]);
        (&raw mut (*this).Description).write([(0 as libc::c_char); 44]);
        (&raw mut (*this).IntroMovie).write(VQType_VQ_NONE);
        (&raw mut (*this).BriefMovie).write(VQType_VQ_NONE);
        (&raw mut (*this).WinMovie).write(VQType_VQ_NONE);
        (&raw mut (*this).WinMovie2).write(VQType_VQ_NONE);
        (&raw mut (*this).WinMovie3).write(VQType_VQ_NONE);
        (&raw mut (*this).WinMovie4).write(VQType_VQ_NONE);
        (&raw mut (*this).LoseMovie).write(VQType_VQ_NONE);
        (&raw mut (*this).ActionMovie).write(VQType_VQ_NONE);
        (&raw mut (*this).BriefingText).write([(0 as libc::c_char); 1024]);
        (&raw mut (*this).TransitTheme).write(ThemeType_THEME_NONE);
        (&raw mut (*this).PlayerHouse).write(HousesType_HOUSE_GREECE);
        fixed::construct_1(&raw mut (*this).CarryOverPercent, 0);
        (&raw mut (*this).CarryOverMoney).write(0);
        (&raw mut (*this).CarryOverCap).write(0);
        (&raw mut (*this).Percent).write(0);
        (&raw mut (*this).GlobalFlags).write([false; 30]);
        (&raw mut (*this).Views).write([0_i16; 4]);
        (&raw mut (*this).BridgeCount).write(0);
        (&raw mut (*this).CarryOverTimer).write(0);
        (&raw mut (*this).IsBridgeChanged).write((false as u32));
        (&raw mut (*this).IsGlobalChanged).write((false as u32));
        (&raw mut (*this).IsToCarryOver).write((false as u32));
        (&raw mut (*this).IsToInherit).write((false as u32));
        (&raw mut (*this).IsTanyaEvac).write((false as u32));
        (&raw mut (*this).IsFadingBW).write((false as u32));
        (&raw mut (*this).IsFadingColor).write((false as u32));
        (&raw mut (*this).IsEndOfGame).write((false as u32));
        (&raw mut (*this).IsInheritTimer).write((false as u32));
        (&raw mut (*this).IsNoSpyPlane).write((false as u32));
        (&raw mut (*this).IsSkipScore).write((false as u32));
        (&raw mut (*this).IsOneTimeOnly).write((false as u32));
        (&raw mut (*this).IsNoMapSel).write((false as u32));
        (&raw mut (*this).IsTruckCrate).write((false as u32));
        (&raw mut (*this).IsMoneyTiberium).write((false as u32));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).FadeTimer, 0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[i16; 101]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i16>() as usize))))
            {
                'for_body: {
                    (*this).Waypoint[(index) as usize] = (-1_i32 as i16);
                }
                index.postfix_inc();
            }
        }
        (unsafe { strcpy_148((*this).Description.as_mut_ptr(), c"".as_ptr()) });
        (unsafe { strcpy_148((*this).ScenarioName.as_mut_ptr(), c"".as_ptr()) });
        (unsafe { strcpy_148((*this).BriefingText.as_mut_ptr(), c"".as_ptr()) });
        {
            let mut __tmp_0 = { ((*this).GlobalFlags.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[bool; 30]>() {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_0
        };
        {
            let mut __tmp_1 = { ((*this).Views.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<[i16; 4]>() {
                *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
            }
            __tmp_1
        };
    }
}
pub static mut _build_tech_41: std::cell::LazyCell<[i32; 11]> =
    std::cell::LazyCell::new(|| unsafe { [2, 2, 4, 5, 7, 8, 9, 10, 11, 12, 13] });
impl ScenarioClass {
    pub unsafe fn Do_BW_Fade(this: *mut Self) {
        (*this).IsFadingBW = (true as u32);
        (*this).IsFadingColor = (false as u32);
        (unsafe {
            CDTimerClass_FrameTimerClass_::operator_assign_3(
                &raw mut (*this).FadeTimer,
                ((1) * (15)),
            )
        });
    }
}
impl ScenarioClass {
    pub unsafe fn Do_Fade_AI(this: *mut Self) {
        if ((*this).IsFadingColor != 0) {
            if (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq(&raw const (*this).FadeTimer, 0)
            }) {
                (*this).IsFadingColor = (false as u32);
            }
            let mut newsat: fixed = {
                let mut __tmp_2: fixed = <fixed>::zero_init();
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    (unsafe {
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_5(
                            &raw mut _rvalue,
                            (((1) * (15))
                                - (unsafe {
                                    CDTimerClass_FrameTimerClass_::to_i32(
                                        &raw const (*this).FadeTimer,
                                    )
                                })),
                            ((1) * (15)),
                        );
                        fixed::operator_mul_15(
                            &(*{
                                (unsafe {
                                    OptionsClass::Get_Saturation(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_114,
                                        )),
                                        &raw mut __tmp_2,
                                    )
                                });
                                &mut __tmp_2
                            }),
                            &raw mut __v,
                            &mut _rvalue,
                        )
                    });
                    __v
                }
            };
            (unsafe {
                let mut _arg2: fixed = {
                    let mut __v: fixed = <fixed>::zero_init();
                    (unsafe {
                        OptionsClass::Get_Brightness(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_114)),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                let mut _arg3: fixed = <fixed>::zero_init();
                ConstructFromUnsafe::construct_from(&raw mut _arg3, &newsat);
                let mut _arg4: fixed = {
                    let mut __v: fixed = <fixed>::zero_init();
                    (unsafe {
                        OptionsClass::Get_Tint(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_114)),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                let mut _arg5: fixed = {
                    let mut __v: fixed = <fixed>::zero_init();
                    (unsafe {
                        OptionsClass::Get_Contrast(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_114)),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                OptionsClass::Adjust_Palette(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_114)),
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_112)),
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_113)),
                    &mut _arg2,
                    &mut _arg3,
                    &mut _arg4,
                    &mut _arg5,
                )
            });
            (unsafe {
                PaletteClass::Set_1(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_113)),
                )
            });
        }
        if ((*this).IsFadingBW != 0) {
            if (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq(&raw const (*this).FadeTimer, 0)
            }) {
                (*this).IsFadingBW = (false as u32);
            }
            let mut newsat: fixed = {
                let mut __tmp_3: fixed = <fixed>::zero_init();
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    (unsafe {
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_5(
                            &raw mut _rvalue,
                            (unsafe {
                                CDTimerClass_FrameTimerClass_::to_i32(&raw const (*this).FadeTimer)
                            }),
                            ((1) * (15)),
                        );
                        fixed::operator_mul_15(
                            &(*{
                                (unsafe {
                                    OptionsClass::Get_Saturation(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_114,
                                        )),
                                        &raw mut __tmp_3,
                                    )
                                });
                                &mut __tmp_3
                            }),
                            &raw mut __v,
                            &mut _rvalue,
                        )
                    });
                    __v
                }
            };
            (unsafe {
                let mut _arg2: fixed = {
                    let mut __v: fixed = <fixed>::zero_init();
                    (unsafe {
                        OptionsClass::Get_Brightness(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_114)),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                let mut _arg3: fixed = <fixed>::zero_init();
                ConstructFromUnsafe::construct_from(&raw mut _arg3, &newsat);
                let mut _arg4: fixed = {
                    let mut __v: fixed = <fixed>::zero_init();
                    (unsafe {
                        OptionsClass::Get_Tint(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_114)),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                let mut _arg5: fixed = {
                    let mut __v: fixed = <fixed>::zero_init();
                    (unsafe {
                        OptionsClass::Get_Contrast(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_114)),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                OptionsClass::Adjust_Palette(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_114)),
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_112)),
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_113)),
                    &mut _arg2,
                    &mut _arg3,
                    &mut _arg4,
                    &mut _arg5,
                )
            });
            (unsafe {
                PaletteClass::Set_1(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_113)),
                )
            });
            if !((*this).IsFadingBW != 0) {
                (*this).IsFadingColor = (true as u32);
                (unsafe {
                    CDTimerClass_FrameTimerClass_::operator_assign_3(
                        &raw mut (*this).FadeTimer,
                        ((1) * (15)),
                    )
                });
            }
        }
    }
}
impl ScenarioClass {
    pub unsafe fn Set_Global_To(this: *mut Self, mut global: i32, mut value: bool) -> bool {
        if (((global as u32) as usize)
            < ((::std::mem::size_of::<[bool; 30]>() as usize)
                .wrapping_div((::std::mem::size_of::<bool>() as usize))))
        {
            let mut previous: bool = (*this).GlobalFlags[(global) as usize];
            if ((previous as i32) != (value as i32)) {
                (*this).GlobalFlags[(global) as usize] = value;
                (*this).IsGlobalChanged = (true as u32);
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            TriggerHeap::Count(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Triggers_111,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut tp: *mut TriggerClass = (unsafe {
                                TriggerHeap::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Triggers_111,
                                    )),
                                    index,
                                )
                            });
                            if ((((*(*tp).Class).Event1.Event as i32)
                                == (TEventType_TEVENT_GLOBAL_SET as i32))
                                || (((*(*tp).Class).Event1.Event as i32)
                                    == (TEventType_TEVENT_GLOBAL_CLEAR as i32)))
                                && (((*(*tp).Class).Event1.Data.Value) == (global))
                            {
                                (unsafe {
                                    let _arg0: *mut TriggerEventClass = &mut (*tp).Event1;
                                    TriggerEventClass::Reset_2(
                                        &raw mut (*(*tp).Class).Event2,
                                        _arg0,
                                    )
                                });
                            }
                            if ((((*(*tp).Class).Event2.Event as i32)
                                == (TEventType_TEVENT_GLOBAL_SET as i32))
                                || (((*(*tp).Class).Event2.Event as i32)
                                    == (TEventType_TEVENT_GLOBAL_CLEAR as i32)))
                                && (((*(*tp).Class).Event2.Data.Value) == (global))
                            {
                                (unsafe {
                                    let _arg0: *mut TriggerEventClass = &mut (*tp).Event1;
                                    TriggerEventClass::Reset_2(
                                        &raw mut (*(*tp).Class).Event1,
                                        _arg0,
                                    )
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            return (previous);
        }
        return (false);
    }
}
pub unsafe fn Start_Scenario_149(mut name: *mut libc::c_char, mut briefing: bool) -> bool {
    (unsafe {
        ThemeClass::Stop(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_115)))
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_130)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SaveTanya_131));
    if !(unsafe { Read_Scenario_150(name) }) {
        return (false);
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        let mut temp: RemapControlType = <RemapControlType>::default();
        {
            let mut __tmp_4 = { ((&mut temp as *mut RemapControlType) as *mut ::libc::c_void) };
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                        [(PlayerColorType_PCOLOR_LTBLUE) as usize]
                        as *mut RemapControlType) as *const ::libc::c_void),
                    __tmp_4,
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            __tmp_4
        };
        {
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                        [(PlayerColorType_PCOLOR_BLUE) as usize]
                        as *mut RemapControlType) as *const ::libc::c_void),
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                        [(PlayerColorType_PCOLOR_LTBLUE) as usize]
                        as *mut RemapControlType) as *mut ::libc::c_void),
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                [(PlayerColorType_PCOLOR_LTBLUE) as usize] as *mut RemapControlType)
                as *mut ::libc::c_void)
        };
        {
            let mut __tmp_5 = { ((&mut temp as *mut RemapControlType) as *const ::libc::c_void) };
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_5,
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                        [(PlayerColorType_PCOLOR_BLUE) as usize]
                        as *mut RemapControlType) as *mut ::libc::c_void),
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                [(PlayerColorType_PCOLOR_BLUE) as usize] as *mut RemapControlType)
                as *mut ::libc::c_void)
        };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_129)) = -1_i32;
    (unsafe {
        ThemeClass::Stop(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_115)))
    });
    if briefing {
        (unsafe { Hide_Mouse_120() });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_44)),
            )
        });
        (unsafe { Show_Mouse_121() });
        (unsafe {
            Play_Movie_123((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IntroMovie)
        });
        (unsafe {
            Play_Movie_123((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BriefMovie)
        });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        == (GameType_GAME_NORMAL as i32))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BriefMovie as i32)
            == (VQType_VQ_NONE as i32))
    {
        (unsafe { Display_Briefing_Text_GlyphX_144() });
    }
    if briefing {
        (unsafe { Hide_Mouse_120() });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_44)),
            )
        });
        (unsafe { Show_Mouse_121() });
        (unsafe {
            let _arg0: VQType =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ActionMovie;
            let _arg1: ThemeType =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).TransitTheme;
            Play_Movie_124(_arg0, _arg1)
        });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).TransitTheme as i32)
        == (ThemeType_THEME_NONE as i32))
    {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_115)),
                ThemeType_THEME_FIRST,
            )
        });
    }
    (unsafe {
        OptionsClass::Set(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_114)))
    });
    return (true);
}
pub unsafe fn Set_Scenario_Difficulty_151(mut difficulty: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        'switch: {
            match { difficulty } {
                __v if __v == 0 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_88,
                            ))),
                            DiffType_DIFF_EASY,
                        )
                    });
                    break 'switch;
                }
                __v if __v == 1 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_88,
                            ))),
                            DiffType_DIFF_NORMAL,
                        )
                    });
                    break 'switch;
                }
                __v if __v == 2 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_88,
                            ))),
                            DiffType_DIFF_HARD,
                        )
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
}
pub unsafe fn Read_Scenario_150(mut name: *mut libc::c_char) -> bool {
    (unsafe { Clear_Scenario_152() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_132)).postfix_inc();
    if (unsafe { Read_Scenario_INI_153(name, false) }) {
        (unsafe { Fill_In_Data_154() });
        (unsafe {
            let _arg2: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellWidth;
            let _arg3: i32 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellHeight;
            MapClass::Set_View_Dimensions(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                0,
                0,
                _arg2,
                _arg3,
            )
        });
    } else {
        let mut message: [libc::c_char; 200] = [(0 as libc::c_char); 200];
        if !(name).is_null() {
            (unsafe {
                sprintf_33(
                    message.as_mut_ptr(),
                    c"Failed to load scenario %s".as_ptr(),
                    Box::new([(name).into()]),
                )
            });
            (unsafe { GlyphX_Debug_Print_63((message.as_mut_ptr()).cast_const()) });
        } else {
            (unsafe { GlyphX_Debug_Print_63(c"Failed to load scenario".as_ptr()) });
        };
        return (false);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_132)).postfix_dec();
    return (true);
}
pub unsafe fn Fill_In_Data_154() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_132)).postfix_inc();
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index)
        < (unsafe {
            HeapStub_BuildingClass_ptr_::Count(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_91)),
            )
        }))
    {
        'for_body: {
            (unsafe {
                BuildingClass::Update_Buildables(
                    &raw mut (*(unsafe {
                        HeapStub_BuildingClass_ptr_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_91)),
                            index,
                        )
                    })),
                )
            });
        }
        index.postfix_inc();
    }
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
            true,
        )
    });
    (unsafe {
        MapClass::Zone_Reset(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
            15,
        )
    });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_85)) {
        (unsafe {
            SidebarClass::Activate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                1,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Views[(0) as usize] = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Views[(1) as usize] = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Views[(2) as usize] = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Views[(3) as usize] =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Waypoint
                            [(WaypointEnum_WAYPT_HOME) as usize];
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Views[(3) as usize]
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Views[(2) as usize]
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Views[(1) as usize]
        };
        (unsafe {
            MapClass::Set_Tactical_Position(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                (unsafe {
                    Cell_Coord_39(
                        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Waypoint
                            [(WaypointEnum_WAYPT_HOME) as usize]
                            as i32)
                            - (((128) * (4)) * (1)))
                            - ((5) * (1))) as i16),
                    )
                }),
            )
        });
    }
    index = 0;
    'loop_: while ((index)
        < (unsafe {
            HeapStub_TriggerTypeClass_ptr_::Count(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_97)),
            )
        }))
    {
        'for_body: {
            let mut tp: *mut TriggerTypeClass = (unsafe {
                HeapStub_TriggerTypeClass_ptr_::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_97)),
                    index,
                )
            });
            assert!(!((tp).is_null()));
            if (((unsafe { TriggerTypeClass::Attaches_To(&raw mut (*tp)) })
                & (AttachType_ATTACH_MAP as i32))
                != 0)
            {
                (unsafe {
                    TriggerListStub::Add(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_99)),
                        (unsafe { Find_Or_Make_102(tp) }),
                    )
                });
            }
            if (((unsafe { TriggerTypeClass::Attaches_To(&raw mut (*tp)) })
                & (AttachType_ATTACH_GENERAL as i32))
                != 0)
            {
                (unsafe {
                    TriggerListStub::Add(
                        &raw mut (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut LogicTriggers_100,
                        )),
                        (unsafe { Find_Or_Make_102(tp) }),
                    )
                });
            }
            if (((unsafe { TriggerTypeClass::Attaches_To(&raw mut (*tp)) })
                & (AttachType_ATTACH_HOUSE as i32))
                != 0)
            {
                (unsafe {
                    let _arg0: *mut TriggerClass = (unsafe { Find_Or_Make_102(tp) });
                    TriggerListStub::Add(
                        &raw mut (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut HouseTriggers_101,
                        ))[((*tp).House) as usize],
                        _arg0,
                    )
                });
            }
        }
        index.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_132)).postfix_dec();
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    x = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellX) - (1));
    'loop_: while ((x)
        < ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellX)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellWidth))
            + (1)))
    {
        'for_body: {
            (*(unsafe {
                let _c: i16 = (unsafe {
                    XY_Cell_38(
                        x,
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellY)
                            - (1)),
                    )
                });
                MapClass::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                    _c,
                )
            }))
            .IsVisible = match (
                { true },
                &mut ((*(unsafe {
                    let _c: i16 = (unsafe {
                        XY_Cell_38(
                            x,
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellY)
                                - (1)),
                        )
                    });
                    MapClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                        _c,
                    )
                }))
                .IsMapped),
            ) {
                (__tmp_6, __tmp_7) => {
                    (*__tmp_7) = __tmp_6;
                    (*__tmp_7)
                }
            };
            (*(unsafe {
                let _c: i16 = (unsafe {
                    XY_Cell_38(
                        x,
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117))
                                .MapCellHeight)),
                    )
                });
                MapClass::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                    _c,
                )
            }))
            .IsVisible = match (
                { true },
                &mut ((*(unsafe {
                    let _c: i16 = (unsafe {
                        XY_Cell_38(
                            x,
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellY)
                                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117))
                                    .MapCellHeight)),
                        )
                    });
                    MapClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                        _c,
                    )
                }))
                .IsMapped),
            ) {
                (__tmp_8, __tmp_9) => {
                    (*__tmp_9) = __tmp_8;
                    (*__tmp_9)
                }
            };
        }
        x.postfix_inc();
    }
    y = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellY;
    'loop_: while ((y)
        < (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellY)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellHeight)))
    {
        'for_body: {
            (*(unsafe {
                let _c: i16 = (unsafe {
                    XY_Cell_38(
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellX)
                            - (1)),
                        y,
                    )
                });
                MapClass::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                    _c,
                )
            }))
            .IsVisible = match (
                { true },
                &mut ((*(unsafe {
                    let _c: i16 = (unsafe {
                        XY_Cell_38(
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellX)
                                - (1)),
                            y,
                        )
                    });
                    MapClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                        _c,
                    )
                }))
                .IsMapped),
            ) {
                (__tmp_10, __tmp_11) => {
                    (*__tmp_11) = __tmp_10;
                    (*__tmp_11)
                }
            };
            (*(unsafe {
                let _c: i16 = (unsafe {
                    XY_Cell_38(
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellX)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117))
                                .MapCellWidth)),
                        y,
                    )
                });
                MapClass::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                    _c,
                )
            }))
            .IsVisible = match (
                { true },
                &mut ((*(unsafe {
                    let _c: i16 = (unsafe {
                        XY_Cell_38(
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellX)
                                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117))
                                    .MapCellWidth)),
                            y,
                        )
                    });
                    MapClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                        _c,
                    )
                }))
                .IsMapped),
            ) {
                (__tmp_12, __tmp_13) => {
                    (*__tmp_13) = __tmp_12;
                    (*__tmp_13)
                }
            };
        }
        y.postfix_inc();
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsToInherit != 0) {
        let mut cptr: *mut CarryoverClass =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103));
        'loop_: while !((cptr).is_null()) {
            (unsafe { CarryoverClass::Create(&raw mut (*cptr)) });
            cptr = ((unsafe { CarryoverClass::Get_Next(&raw mut (*cptr)) }) as *mut CarryoverClass);
        }
    }
    index = 0;
    'loop_: while ((index)
        < (unsafe {
            HeapStub_TriggerTypeClass_ptr_::Count(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_97)),
            )
        }))
    {
        'for_body: {
            let mut tp: *mut TriggerTypeClass = (unsafe {
                HeapStub_TriggerTypeClass_ptr_::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_97)),
                    index,
                )
            });
            if (((*tp).Action1.Action as i32) == (TActionType_TACTION_ALLOWWIN as i32))
                || ((((*tp).ActionControl as i32) != (MPGameModeType_MULTI_ONLY as i32))
                    && (((*tp).Action2.Action as i32) == (TActionType_TACTION_ALLOWWIN as i32)))
            {
                (*(unsafe { HouseClass::As_Pointer((*tp).House) }))
                    .Blockage
                    .postfix_inc();
            }
        }
        index.postfix_inc();
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsMoneyTiberium != 0) {
        {
            let mut house: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                    if !((hptr).is_null()) {
                        let mut tomove: i32 = (((*hptr).Capacity) - ((*hptr).Tiberium));
                        (*hptr).Credits -= tomove;
                        (*hptr).Tiberium += tomove;
                    }
                }
                (unsafe {
                    let _h: *mut HousesType = &mut house;
                    operator_post_inc_106(_h, 0)
                });
            }
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BridgeCount = (unsafe {
        MapClass::Intact_Bridge_Count(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
        )
    });
    (unsafe {
        MapClass::All_To_Look(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)),
            true,
        )
    });
}
pub unsafe fn Post_Load_Game_155(mut load_multi: i32) {
    (unsafe {
        let _arg2: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellWidth;
        let _arg3: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellHeight;
        MapClass::Set_View_Dimensions(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
            0,
            0,
            _arg2,
            _arg3,
        )
    });
    if !(load_multi != 0) {
        (unsafe {
            MapClass::Overpass(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)))
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BridgeCount = (unsafe {
        MapClass::Intact_Bridge_Count(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
        )
    });
    (unsafe {
        MapClass::Zone_Reset(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
            15,
        )
    });
}
pub unsafe fn Clear_Scenario_152() {
    (unsafe {
        CDTimerClass_FrameTimerClass_::operator_assign_3(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).MissionTimer,
            0,
        )
    });
    (unsafe {
        CDTimerClass_FrameTimerClass_::Stop(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).MissionTimer,
        )
    });
    (unsafe {
        TTimerClass_FrameTimerClass_::operator_assign_3(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Timer,
            0,
        )
    });
    (unsafe {
        CDTimerClass_FrameTimerClass_::operator_assign_3(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ShroudTimer,
            0,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IntroMovie = VQType_VQ_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BriefMovie = VQType_VQ_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie = VQType_VQ_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie2 = VQType_VQ_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie3 = VQType_VQ_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie4 = VQType_VQ_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).LoseMovie = VQType_VQ_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ActionMovie = VQType_VQ_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsNoSpyPlane = (false as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsTanyaEvac = (false as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsEndOfGame = (false as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsInheritTimer = (false as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsToCarryOver = (false as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsSkipScore = (false as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsOneTimeOnly = (false as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsTruckCrate = (false as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsMoneyTiberium = (false as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsNoMapSel = (false as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverCap = 0;
    (unsafe {
        let mut _arg0: fixed = <fixed>::zero_init();
        fixed::construct_1(&raw mut _arg0, 0);
        assign_unsafe!(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverPercent = _arg0
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).TransitTheme = ThemeType_THEME_NONE;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Percent = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
            .GlobalFlags
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[bool; 30]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
            .GlobalFlags
            .as_mut_ptr() as *mut ::libc::c_void)
    };
    (unsafe {
        TriggerListStub::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_99)),
        )
    });
    (unsafe {
        TriggerListStub::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_100)),
        )
    });
    {
        let mut house: HousesType = HousesType_HOUSE_FIRST;
        'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                (unsafe {
                    TriggerListStub::Clear(
                        &raw mut (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut HouseTriggers_101,
                        ))[(house) as usize],
                    )
                });
            }
            (unsafe {
                let _h: *mut HousesType = &mut house;
                operator_post_inc_106(_h, 0)
            });
        }
    }
    (unsafe {
        MapClass::Init_Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)))
    });
    (unsafe {
        ScoreRec::Init(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_80)))
    });
    (unsafe {
        LogicRec::Init(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_82)))
    });
    (unsafe { HouseClass::Init() });
    (unsafe { ObjectClass::Init() });
    (unsafe { TeamTypeClass::Init() });
    (unsafe { TeamClass::Init() });
    (unsafe { TriggerClass::Init() });
    (unsafe { TriggerTypeClass::Init() });
    (unsafe { AircraftClass::Init() });
    (unsafe { AnimClass::Init() });
    (unsafe { BuildingClass::Init() });
    (unsafe { BulletClass::Init() });
    (unsafe { InfantryClass::Init() });
    (unsafe { OverlayClass::Init() });
    (unsafe { SmudgeClass::Init() });
    (unsafe { TemplateClass::Init() });
    (unsafe { TerrainClass::Init() });
    (unsafe { UnitClass::Init() });
    (unsafe { VesselClass::Init() });
    (unsafe { FactoryClass::Init() });
    (unsafe { BaseRec::Init(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_81))) });
    (unsafe {
        CurrentObjectRec::Clear_All(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_83)),
        )
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (WaypointEnum_WAYPT_COUNT as i32)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Waypoint
                    [(index) as usize] = (-1_i32 as i16);
            }
            index.postfix_inc();
        }
    }
}
pub unsafe fn Do_Win_156() {
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe { Hide_Mouse_120() });
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_115)),
            ThemeType_THEME_QUIET,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).GameName[(0) as usize] =
            (0 as libc::c_char);
    }
    let mut x: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).TacPixelX)
        + ((unsafe {
            Lepton_To_Pixel_134(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).TacLeptonWidth,
            )
        }) / (2)));
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
        || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsSkipScore != 0))
    {
        (unsafe {
            Set_Logic_Page_137(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_47)))
        });
        (unsafe {
            MapClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                true,
            )
        });
        (unsafe {
            MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)))
        });
        (unsafe {
            Fancy_Text_Print_104(
                1004,
                x,
                ((90) * (1)),
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                    [(PlayerColorType_PCOLOR_RED) as usize]
                    as *mut RemapControlType),
                0,
                ((((1) | (8)) | (32)) | (4)),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_58)) = ((60) * (3));
        'loop_: while (unsafe { Is_Speaking_76() }) {}
        (unsafe { Speak_77(VoxType_VOX_ACCOMPLISHED) });
        'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_58)) != 0)
            || (unsafe { Is_Speaking_76() })
        {
            (unsafe { Call_Back_50() });
        }
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Play) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                .GamesPlayed
                .postfix_inc();
            (unsafe { Multi_Score_Presentation_135() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                .CurGame
                .postfix_inc();
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).CurGame) >= (16)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).CurGame =
                    ((16) - (1));
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_55)) = 0;
        (unsafe { Show_Mouse_121() });
        return;
    }
    (unsafe { Hide_Mouse_120() });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_44)),
        )
    });
    (unsafe { Show_Mouse_121() });
    (unsafe { Play_Movie_123((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie) });
    (unsafe {
        Play_Movie_123((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie2)
    });
    (unsafe {
        Play_Movie_123((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie3)
    });
    (unsafe {
        Play_Movie_123((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie4)
    });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49))),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SaveTanya_131)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_130));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverTimer = (unsafe {
        CDTimerClass_FrameTimerClass_::to_i32(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).MissionTimer,
        )
    });
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Play) {
        (unsafe {
            KeyboardClass::Clear(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49))),
            )
        });
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsSkipScore != 0) {
            (unsafe {
                ScoreRec::Presentation(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_80)),
                )
            });
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsOneTimeOnly != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_55)) = (false as i32);
            (unsafe { Show_Mouse_121() });
            return;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsNoMapSel != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ScenarioName[(6) as usize] =
                ('B' as libc::c_char);
        } else {
            (unsafe {
                ScenarioClass::Set_Scenario_Name_3(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)),
                    (unsafe { Map_Selection_71() }),
                )
            });
        }
        (unsafe {
            KeyboardClass::Clear(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49))),
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverMoney =
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))).Credits;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsToCarryOver != 0) {
        'loop_: while !(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103)).is_null() {
            let mut cptr: *mut CarryoverClass = ((unsafe {
                CarryoverClass::Get_Next(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103))),
                )
            }) as *mut CarryoverClass);
            (unsafe {
                CarryoverClass::Remove(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103))),
                )
            });
            {
                let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103)) = cptr;
        }
        {
            let mut building_index: i32 = 0;
            'loop_: while ((building_index)
                < (unsafe {
                    HeapStub_BuildingClass_ptr_::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_91)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        HeapStub_BuildingClass_ptr_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_91)),
                            building_index,
                        )
                    });
                    if ((!(building).is_null()) && (!((*building).IsInLimbo)))
                        && (((*building).Strength) > (0))
                    {
                        let mut cptr: *mut CarryoverClass = {
                            let __p: *mut CarryoverClass =
                                Box::leak(Box::new(<CarryoverClass>::zero_init()));
                            CarryoverClass::construct_1(__p, building);
                            __p
                        };
                        if !(cptr).is_null() {
                            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103))
                                .is_null()
                            {
                                (unsafe {
                                    CarryoverClass::Add_Tail(
                                        &raw mut (*cptr),
                                        &mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Carryover_103,
                                        ))),
                                    )
                                });
                            } else {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103)) =
                                    cptr;
                            }
                        }
                    }
                }
                building_index.postfix_inc();
            }
        }
        {
            let mut unit_index: i32 = 0;
            'loop_: while ((unit_index)
                < (unsafe {
                    HeapStub_UnitClass_ptr_::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_92)),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (unsafe {
                        HeapStub_UnitClass_ptr_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_92)),
                            unit_index,
                        )
                    });
                    if ((!(unit).is_null()) && (!((*unit).IsInLimbo))) && (((*unit).Strength) > (0))
                    {
                        let mut cptr: *mut CarryoverClass = {
                            let __p: *mut CarryoverClass =
                                Box::leak(Box::new(<CarryoverClass>::zero_init()));
                            CarryoverClass::construct_2(__p, unit);
                            __p
                        };
                        if !(cptr).is_null() {
                            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103))
                                .is_null()
                            {
                                (unsafe {
                                    CarryoverClass::Add_Tail(
                                        &raw mut (*cptr),
                                        &mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Carryover_103,
                                        ))),
                                    )
                                });
                            } else {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103)) =
                                    cptr;
                            }
                        }
                    }
                }
                unit_index.postfix_inc();
            }
        }
        {
            let mut infantry_index: i32 = 0;
            'loop_: while ((infantry_index)
                < (unsafe {
                    HeapStub_InfantryClass_ptr_::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_93)),
                    )
                }))
            {
                'for_body: {
                    let mut infantry: *mut InfantryClass = (unsafe {
                        HeapStub_InfantryClass_ptr_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_93)),
                            infantry_index,
                        )
                    });
                    if ((!(infantry).is_null()) && (!((*infantry).IsInLimbo)))
                        && (((*infantry).Strength) > (0))
                    {
                        let mut cptr: *mut CarryoverClass = {
                            let __p: *mut CarryoverClass =
                                Box::leak(Box::new(<CarryoverClass>::zero_init()));
                            CarryoverClass::construct_3(__p, infantry);
                            __p
                        };
                        if !(cptr).is_null() {
                            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103))
                                .is_null()
                            {
                                (unsafe {
                                    CarryoverClass::Add_Tail(
                                        &raw mut (*cptr),
                                        &mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Carryover_103,
                                        ))),
                                    )
                                });
                            } else {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103)) =
                                    cptr;
                            }
                        }
                    }
                }
                infantry_index.postfix_inc();
            }
        }
        {
            let mut vessel_index: i32 = 0;
            'loop_: while ((vessel_index)
                < (unsafe {
                    HeapStub_VesselClass_ptr_::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_94)),
                    )
                }))
            {
                'for_body: {
                    let mut vessel: *mut VesselClass = (unsafe {
                        HeapStub_VesselClass_ptr_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_94)),
                            vessel_index,
                        )
                    });
                    if ((!(vessel).is_null()) && (!((*vessel).IsInLimbo)))
                        && (((*vessel).Strength) > (0))
                    {
                        let mut cptr: *mut CarryoverClass = {
                            let __p: *mut CarryoverClass =
                                Box::leak(Box::new(<CarryoverClass>::zero_init()));
                            CarryoverClass::construct_4(__p, vessel);
                            __p
                        };
                        if !(cptr).is_null() {
                            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103))
                                .is_null()
                            {
                                (unsafe {
                                    CarryoverClass::Add_Tail(
                                        &raw mut (*cptr),
                                        &mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Carryover_103,
                                        ))),
                                    )
                                });
                            } else {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_103)) =
                                    cptr;
                            }
                        }
                    }
                }
                vessel_index.postfix_inc();
            }
        }
    }
    (unsafe {
        Start_Scenario_149(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr(),
            true,
        )
    });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsInheritTimer != 0) {
        (unsafe {
            let _v: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverTimer;
            CDTimerClass_FrameTimerClass_::operator_assign_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).MissionTimer,
                _v,
            )
        });
        (unsafe {
            CDTimerClass_FrameTimerClass_::Start(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).MissionTimer,
            )
        });
    }
    (unsafe {
        MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)))
    });
    (unsafe {
        PaletteClass::Set_2(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_113)),
            ((60) / (8)),
            Some(Call_Back_50),
        )
    });
    (unsafe { Show_Mouse_121() });
}
pub unsafe fn Do_Lose_157() {
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe { Hide_Mouse_120() });
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_115)),
            ThemeType_THEME_QUIET,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).GameName[(0) as usize] =
            (0 as libc::c_char);
    }
    let mut x: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).TacPixelX)
        + ((unsafe {
            Lepton_To_Pixel_134(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).TacLeptonWidth,
            )
        }) / (2)));
    (unsafe {
        Set_Logic_Page_137(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_47)))
    });
    (unsafe {
        Fancy_Text_Print_104(
            1005,
            x,
            ((90) * (1)),
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                [(PlayerColorType_PCOLOR_RED) as usize] as *mut RemapControlType),
            0,
            ((((1) | (8)) | (32)) | (4)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_58)) = ((60) * (3));
    'loop_: while (unsafe { Is_Speaking_76() }) {}
    (unsafe { Speak_77(VoxType_VOX_FAIL) });
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_58)) != 0)
        || (unsafe { Is_Speaking_76() })
    {
        (unsafe { Call_Back_50() });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Play) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                .GamesPlayed
                .postfix_inc();
            (unsafe { Multi_Score_Presentation_135() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                .CurGame
                .postfix_inc();
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).CurGame) >= (16)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).CurGame =
                    ((16) - (1));
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_55)) = 0;
        (unsafe { Show_Mouse_121() });
        return;
    }
    (unsafe { Hide_Mouse_120() });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_44)),
        )
    });
    (unsafe { Show_Mouse_121() });
    (unsafe {
        Play_Movie_123((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).LoseMovie)
    });
    (unsafe {
        PaletteClass::Set_1(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_113)),
        )
    });
    (unsafe { Show_Mouse_121() });
    if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Play))
        && (!(unsafe { WWMessageBox::Process_1(&mut <WWMessageBox>::default(), 1007, 1001, 1002) }))
    {
        (unsafe { Hide_Mouse_120() });
        (unsafe {
            KeyboardClass::Clear(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49))),
            )
        });
        (unsafe {
            Start_Scenario_149(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                    .ScenarioName
                    .as_mut_ptr(),
                false,
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsInheritTimer != 0) {
            (unsafe {
                let _v: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverTimer;
                CDTimerClass_FrameTimerClass_::operator_assign_3(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).MissionTimer,
                    _v,
                )
            });
            (unsafe {
                CDTimerClass_FrameTimerClass_::Start(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).MissionTimer,
                )
            });
        }
        (unsafe {
            MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)))
        });
    } else {
        (unsafe { Hide_Mouse_120() });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_55)) = 0;
    }
    (unsafe {
        PaletteClass::Set_2(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_113)),
            ((60) / (8)),
            Some(Call_Back_50),
        )
    });
    (unsafe { Show_Mouse_121() });
}
pub unsafe fn Do_Restart_158() {
    object_unsafe!(timer, CDTimerClass_SystemTimerClass_);
    (unsafe { CDTimerClass_SystemTimerClass_::operator_assign_3(&raw mut timer, ((15) * (4))) });
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_115)),
            ThemeType_THEME_QUIET,
        )
    });
    (unsafe { WWMessageBox::Process_2(&mut <WWMessageBox>::default(), 1006, -1_i32) });
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49))),
        )
    });
    (unsafe {
        Start_Scenario_149(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr(),
            false,
        )
    });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsInheritTimer != 0) {
        (unsafe {
            let _v: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverTimer;
            CDTimerClass_FrameTimerClass_::operator_assign_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).MissionTimer,
                _v,
            )
        });
        (unsafe {
            CDTimerClass_FrameTimerClass_::Start(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).MissionTimer,
            )
        });
    }
    'loop_: while ((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const timer) }) > (0)) {
        (unsafe { Call_Back_50() });
    }
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49))),
        )
    });
    (unsafe {
        MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)))
    });
}
pub unsafe fn Restate_Mission_159(
    mut name: *const libc::c_char,
    mut button1: i32,
    mut button2: i32,
) -> bool {
    if !(name).is_null() {
        let mut brief: bool = true;
        let mut buffer: [libc::c_char; 25] = [(0 as libc::c_char); 25];
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BriefMovie as i32)
            != (VQType_VQ_NONE as i32))
        {
            (unsafe {
                sprintf_33(
                    buffer.as_mut_ptr(),
                    c"%s.VQA".as_ptr(),
                    Box::new(
                        [((*std::cell::LazyCell::force_mut(&mut *&raw mut VQName_60))
                            [((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BriefMovie)
                                as usize])
                            .into()],
                    ),
                )
            });
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BriefMovie as i32)
            == (VQType_VQ_NONE as i32))
            || (!({
                let mut __tmp_14: CCFileClass = <CCFileClass>::zero_init();
                (unsafe {
                    CCFileClass::Is_Available(
                        &mut (*{
                            CCFileClass::construct_1(
                                &raw mut __tmp_14,
                                (buffer.as_mut_ptr()).cast_const(),
                            );
                            &mut __tmp_14
                        }),
                    )
                })
            }))
        {
            button2 = 0;
            button1 = -1_i32;
            brief = false;
        }
        if (libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .BriefingText
                .as_mut_ptr())
            .cast_const(),
        ) != 0)
        {
            (unsafe {
                strcpy_148(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_139)).as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                        .BriefingText
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (unsafe {
                GraphicBufferClass::Set_9(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_48)),
                    ((60) / (4)),
                    Some(Call_Back_50),
                )
            });
            if ((unsafe {
                BGMessageBox_160(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_139))
                        .as_mut_ptr())
                    .cast_const(),
                    button2,
                    button1,
                )
            }) != 0)
            {
                return (true);
            }
            if !(brief) {
                return (true);
            }
            return (false);
        }
    }
    return (false);
}
pub unsafe fn BGMessageBox_160(mut msg: *const libc::c_char, mut btn1: i32, mut btn2: i32) -> i32 {
    let mut buffer: [libc::c_char; 511] = [(0 as libc::c_char); 511];
    let mut retval: i32 = 0_i32;
    let mut process: bool = false;
    let mut input: KeyNumType = 0_u8;
    let mut selection: i32 = 0_i32;
    let mut pressed: bool = false;
    let mut curbutton: i32 = 0_i32;
    let mut buttons: [*mut TextButtonClass; 3] = [std::ptr::null_mut(); 3];
    let mut display: i32 = 0_i32;
    let mut realval: [i32; 5] = [0_i32; 5];
    let mut morebutton: i32 = 3;
    let mut b1txt: *const libc::c_char = (unsafe { Text_String_146(btn1) }).cast_const();
    let mut b2txt: *const libc::c_char = (unsafe { Text_String_146(btn2) }).cast_const();
    let mut b3txt: *const libc::c_char = c"MORE".as_ptr();
    let mut briefsnd: *const ::libc::c_void = (unsafe { MFCD::Retrieve(c"BRIEFING.AUD".as_ptr()) });
    (unsafe {
        GadgetClass::Set_Color_Scheme(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                [(PlayerColorType_PCOLOR_TYPE) as usize] as *mut RemapControlType),
        )
    });
    if ((libc::strlen(msg)) <= (((511) - (1)) as usize)) {
        b3txt = c"".as_ptr();
    }
    object_unsafe!(
        seen_buff_save,
        GraphicBufferClass::construct_1(
            (unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_44)),
                )
            }),
            (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_44)),
                )
            }),
            std::ptr::null_mut()
        )
    );
    if (((*b1txt) as i32) == (('\0' as libc::c_char) as i32)) {
        b1txt = b2txt;
        b2txt = c"".as_ptr();
        if (((*b1txt) as i32) == (('\0' as libc::c_char) as i32)) {
            b1txt = std::ptr::null();
        }
    }
    if (((*b2txt) as i32) == (('\0' as libc::c_char) as i32)) {
        b2txt = std::ptr::null();
        if (((*b3txt) as i32) != (('\0' as libc::c_char) as i32)) {
            b2txt = b3txt;
            b3txt = c"".as_ptr();
            morebutton = 1;
        }
    }
    if (((*b3txt) as i32) == (('\0' as libc::c_char) as i32)) {
        b3txt = std::ptr::null();
    }
    (unsafe {
        Fancy_Text_Print_104(
            -1_i32,
            0,
            0,
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                [(PlayerColorType_PCOLOR_TYPE) as usize] as *mut RemapControlType),
            0,
            ((16) | (32)),
        )
    });
    let mut b1char: libc::c_char = (0 as libc::c_char);
    let mut b2char: libc::c_char = (0 as libc::c_char);
    let mut b3char: libc::c_char = (0 as libc::c_char);
    let mut bwidth: i32 = 0_i32;
    let mut bheight: i32 = 0_i32;
    let mut numbuttons: i32 = 0;
    if !(b1txt).is_null() {
        b1char = (({
            let mut __tmp_15 = { ((*b1txt.offset((0) as isize)) as i32) };
            if (0..=255).contains(&__tmp_15) {
                (__tmp_15 as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_15
            }
        }) as libc::c_char);
        bheight = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_56))
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_57)))
            + (2));
        bwidth = (if (((unsafe { String_Pixel_Width_61(b1txt) }) + (8)) > (80)) {
            ((unsafe { String_Pixel_Width_61(b1txt) }) + (8))
        } else {
            (80)
        });
        if !(b2txt).is_null() {
            numbuttons = 2;
            b2char = (({
                let mut __tmp_16 = { ((*b2txt.offset((0) as isize)) as i32) };
                if (0..=255).contains(&__tmp_16) {
                    (__tmp_16 as u8).to_ascii_uppercase() as i32
                } else {
                    __tmp_16
                }
            }) as libc::c_char);
            bwidth = (if (((unsafe { String_Pixel_Width_61(b2txt) }) + (8)) > (bwidth)) {
                ((unsafe { String_Pixel_Width_61(b2txt) }) + (8))
            } else {
                (bwidth)
            });
            if !(b3txt).is_null() {
                numbuttons = 3;
                b3char = (({
                    let mut __tmp_17 = { ((*b3txt.offset((0) as isize)) as i32) };
                    if (0..=255).contains(&__tmp_17) {
                        (__tmp_17 as u8).to_ascii_uppercase() as i32
                    } else {
                        __tmp_17
                    }
                }) as libc::c_char);
                bwidth = (if (((unsafe { String_Pixel_Width_61(b3txt) }) + (8)) > (bwidth)) {
                    ((unsafe { String_Pixel_Width_61(b3txt) }) + (8))
                } else {
                    (bwidth)
                });
            }
        } else {
            numbuttons = 1;
        }
    }
    buffer[((511) - (1)) as usize] = (0 as libc::c_char);
    let mut buffend: i32 = ((511) - (1));
    (unsafe { strncpy_34(buffer.as_mut_ptr(), msg, (((511) - (1)) as usize)) });
    if ((libc::strlen((buffer.as_mut_ptr()).cast_const())) != (libc::strlen(msg))) {
        'loop_: while ((buffer[(buffend) as usize] as i32) != ((' ' as libc::c_char) as i32)) {
            buffend.postfix_dec();
        }
        buffer[(buffend) as usize] = (0 as libc::c_char);
    }
    (unsafe {
        Fancy_Text_Print_104(
            -1_i32,
            0,
            0,
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                [(PlayerColorType_PCOLOR_TYPE) as usize] as *mut RemapControlType),
            0,
            ((16) | (32)),
        )
    });
    let mut width: i32 = 0_i32;
    let mut height: i32 = 0_i32;
    (unsafe { Format_Window_String_65(buffer.as_mut_ptr(), 300, width, height) });
    height += if ((numbuttons) == (0)) { 30 } else { 60 };
    let mut x: i32 = (((unsafe {
        GraphicBufferClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_47)),
        )
    }) - (width))
        / (2));
    let mut y: i32 = (((unsafe {
        GraphicBufferClass::Get_Height(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_47)),
        )
    }) - (height))
        / (2));
    (unsafe {
        Set_Logic_Page_137(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_47)))
    });
    object_unsafe!(
        button1,
        TextButtonClass::construct_2(
            1,
            b1txt,
            2,
            ((x) + (if ((numbuttons) == (1)) {
                (((width) - (bwidth)) >> (1))
            } else {
                10
            })),
            (((y) + (height)) - ((bheight) + (5))),
            bwidth
        )
    );
    object_unsafe!(
        button2,
        TextButtonClass::construct_2(
            2,
            b2txt,
            2,
            (((x) + (width)) - ((bwidth) + (10))),
            (((y) + (height)) - ((bheight) + (5))),
            bwidth
        )
    );
    object_unsafe!(
        button3,
        TextButtonClass::construct_1(3, b3txt, 2, 0, (((y) + (height)) - ((bheight) + (5))))
    );
    button3.X = ((x) + (((width) - (button3.Width)) >> (1)));
    let mut buttonlist: *mut TextButtonClass = std::ptr::null_mut();
    curbutton = 0;
    if (numbuttons != 0) {
        buttonlist = (&mut button1 as *mut TextButtonClass);
        buttons[(0) as usize] = (&mut button1 as *mut TextButtonClass);
        realval[(0) as usize] = 1;
        if ((numbuttons) > (2)) {
            (unsafe { TextButtonClass::Add(&raw mut button3, &mut (*buttonlist)) });
            buttons[(1) as usize] = (&mut button3 as *mut TextButtonClass);
            realval[(1) as usize] = 3;
            (unsafe { TextButtonClass::Add(&raw mut button2, &mut (*buttonlist)) });
            buttons[(2) as usize] = (&mut button2 as *mut TextButtonClass);
            realval[(2) as usize] = 2;
            (unsafe { TextButtonClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
        } else if ((numbuttons) == (2)) {
            (unsafe { TextButtonClass::Add(&raw mut button2, &mut (*buttonlist)) });
            buttons[(1) as usize] = (&mut button2 as *mut TextButtonClass);
            realval[(1) as usize] = 2;
            (unsafe { TextButtonClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
        }
    }
    (unsafe { Hide_Mouse_120() });
    let mut temp: PaletteClass = <PaletteClass>::default();
    let mut filename: *mut libc::c_char = (c"SOVPAPER.PCX".as_ptr()).cast_mut();
    if (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))).Class).House as i32)
        != (HousesType_HOUSE_USSR as i32))
        && (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))).Class).House
            as i32)
            != (HousesType_HOUSE_UKRAINE as i32))
    {
        filename = (c"ALIPAPER.PCX".as_ptr()).cast_mut();
    }
    (unsafe {
        Load_Title_Screen_73(
            (filename).cast_const(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_45))
                as *mut GraphicBufferClass),
            (unsafe { PaletteClass::Get_Data(&raw mut temp) }),
        )
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_45)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_46)),
        )
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_44)),
            &mut seen_buff_save,
        )
    });
    (unsafe {
        Set_Font_Palette_70(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _scorepal_161)).as_mut_ptr(),
        )
    });
    (unsafe { PaletteClass::Set_2(&raw mut temp, ((60) / (4)), Some(Call_Back_50)) });
    let mut bufindex: i32 = 0;
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49))),
        )
    });
    (unsafe {
        Set_Font_Palette_70(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _scorepal_161)).as_mut_ptr(),
        )
    });
    let mut xprint: i32 = ((x) + (20));
    let mut yprint: i32 = ((y) + (25));
    let mut __do_while = true;
    'loop_: while __do_while || (buffer[(*bufindex.prefix_inc()) as usize] != 0) {
        __do_while = false;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_79)).SurfacesRestored {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_79)).SurfacesRestored =
                false;
            (unsafe { Hide_Mouse_120() });
            (unsafe {
                GraphicBufferClass::Blit(
                    &raw mut seen_buff_save,
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_44)),
                )
            });
            display = (true as i32);
            (unsafe { Show_Mouse_121() });
        }
        let mut bufprint: [libc::c_char; 2] = [(0 as libc::c_char); 2];
        bufprint[(1) as usize] = (0 as libc::c_char);
        bufprint[(0) as usize] = buffer[(bufindex) as usize];
        if ((bufprint[(0) as usize] as i32) == (('\r' as libc::c_char) as i32))
            || ((bufprint[(0) as usize] as i32) == (('@' as libc::c_char) as i32))
        {
            xprint = ((x) + (20));
            yprint += ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_56))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_57)));
        } else {
            if ((bufprint[(0) as usize] as i32) != (20)) {
                (unsafe {
                    GraphicBufferClass::Print_10(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_46)),
                        (bufprint.as_mut_ptr()).cast_const(),
                        xprint,
                        yprint,
                        0,
                        0,
                    )
                });
                (unsafe {
                    GraphicBufferClass::Print_10(
                        &raw mut seen_buff_save,
                        (bufprint.as_mut_ptr()).cast_const(),
                        xprint,
                        yprint,
                        0,
                        0,
                    )
                });
                xprint += (unsafe { Char_Pixel_Width_62(bufprint[(0) as usize]) });
            }
        }
        if ((bufprint[(0) as usize] as i32) == (('\r' as libc::c_char) as i32))
            || ((bufprint[(0) as usize] as i32) == (('@' as libc::c_char) as i32))
        {
            (unsafe {
                Play_Sample_138(
                    briefsnd,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Volume_7(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_114)),
                            135,
                        )
                    }),
                )
            });
            object_unsafe!(cd, CDTimerClass_SystemTimerClass_);
            (unsafe { CDTimerClass_SystemTimerClass_::operator_assign_3(&raw mut cd, 5) });
            let mut __do_while = true;
            'loop_: while __do_while
                || ((!(unsafe {
                    KeyboardClass::Check(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49))),
                    )
                })) && ((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const cd) })
                    != 0))
            {
                __do_while = false;
                (unsafe { Call_Back_50() });
            }
        }
    }
    (unsafe { Show_Mouse_121() });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49))),
        )
    });
    if !(buttonlist).is_null() {
        process = true;
        pressed = false;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_79)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_79)).SurfacesRestored =
                    false;
                (unsafe { Hide_Mouse_120() });
                (unsafe {
                    GraphicBufferClass::Blit(
                        &raw mut seen_buff_save,
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_44)),
                    )
                });
                display = (true as i32);
                (unsafe { Show_Mouse_121() });
            }
            if (display != 0) {
                display = (false as i32);
                (unsafe { Hide_Mouse_120() });
                if !(buttonlist).is_null() {
                    (unsafe { TextButtonClass::Draw_All(&raw mut (*buttonlist)) });
                }
                (unsafe { Show_Mouse_121() });
            }
            (unsafe { Call_Back_50() });
            input = (unsafe { TextButtonClass::Input(&raw mut (*buttonlist)) });
            'switch: {
                match { (input as i32) } {
                    __v if __v == ((1) | (32768)) => {
                        selection = realval[(0) as usize];
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == ((KeyNumType_KN_ESC) as i32) => {
                        if ((numbuttons) > (2)) {
                            selection = realval[(1) as usize];
                            pressed = true;
                        } else {
                            selection = realval[(2) as usize];
                            pressed = true;
                        }
                        break 'switch;
                    }
                    __v if __v == ((2) | (32768)) => {
                        selection = 2;
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == ((3) | (32768)) => {
                        selection = realval[(1) as usize];
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == ((KeyNumType_KN_LEFT) as i32) => {
                        if ((numbuttons) > (1)) {
                            (unsafe {
                                TextButtonClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                TextButtonClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                            curbutton.postfix_dec();
                            if ((curbutton) < (0)) {
                                curbutton = ((numbuttons) - (1));
                            }
                            (unsafe {
                                TextButtonClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                TextButtonClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == ((KeyNumType_KN_RIGHT) as i32) => {
                        if ((numbuttons) > (1)) {
                            (unsafe {
                                TextButtonClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                TextButtonClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                            curbutton.postfix_inc();
                            if ((curbutton) > ((numbuttons) - (1))) {
                                curbutton = 0;
                            }
                            (unsafe {
                                TextButtonClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                TextButtonClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == ((KeyNumType_KN_RETURN) as i32) => {
                        selection = ((curbutton) + (1));
                        pressed = true;
                        break 'switch;
                    }
                    _ => {
                        if ((b1char as i32)
                            == ({
                                let mut __tmp_18 = {
                                    (unsafe {
                                        KeyboardClass::To_ASCII(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Keyboard_49,
                                            ))),
                                            (((input as i32) & (255)) as KeyNumType),
                                        )
                                    })
                                };
                                if (0..=255).contains(&__tmp_18) {
                                    (__tmp_18 as u8).to_ascii_uppercase() as i32
                                } else {
                                    __tmp_18
                                }
                            }))
                        {
                            selection = 1;
                            pressed = true;
                        } else if (!((b2txt).is_null()))
                            && ((b2char as i32)
                                == ({
                                    let mut __tmp_19 = {
                                        (unsafe {
                                            KeyboardClass::To_ASCII(
                                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Keyboard_49,
                                                ))),
                                                (((input as i32) & (255)) as KeyNumType),
                                            )
                                        })
                                    };
                                    if (0..=255).contains(&__tmp_19) {
                                        (__tmp_19 as u8).to_ascii_uppercase() as i32
                                    } else {
                                        __tmp_19
                                    }
                                }))
                        {
                            selection = 2;
                            pressed = true;
                        } else if (!((b3txt).is_null()))
                            && ((b3char as i32)
                                == ({
                                    let mut __tmp_20 = {
                                        (unsafe {
                                            KeyboardClass::To_ASCII(
                                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Keyboard_49,
                                                ))),
                                                (((input as i32) & (255)) as KeyNumType),
                                            )
                                        })
                                    };
                                    if (0..=255).contains(&__tmp_20) {
                                        (__tmp_20 as u8).to_ascii_uppercase() as i32
                                    } else {
                                        __tmp_20
                                    }
                                }))
                        {
                            selection = 3;
                            pressed = true;
                        }
                        break 'switch;
                    }
                }
            };
            if pressed {
                'switch: {
                    match { selection } {
                        __v if __v == (1) => {
                            retval = 1;
                            process = false;
                            break 'switch;
                        }
                        __v if __v == (2) => {
                            retval = 0;
                            process = false;
                            break 'switch;
                        }
                        __v if __v == 3 => {
                            retval = 2;
                            process = false;
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                pressed = false;
            }
        }
    } else {
        (unsafe {
            KeyboardClass::Clear(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_49))),
            )
        });
    }
    if ((retval) == ((morebutton) - (1))) && ((libc::strlen(msg)) > (((511) - (1)) as usize)) {
        retval = (unsafe {
            BGMessageBox_160(
                msg.offset((buffend) as isize).offset((1) as isize),
                btn1,
                btn2,
            )
        });
    }
    (unsafe { Hide_Mouse_120() });
    'switch: {
        match { retval } {
            __v if __v == 0 || __v == 1 => {
                (unsafe {
                    GraphicBufferClass::Set_9(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_48)),
                        ((60) / (4)),
                        Some(Call_Back_50),
                    )
                });
                (unsafe {
                    GraphicBufferClass::Clear(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenPage_46)),
                    )
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    (unsafe { Show_Mouse_121() });
    (unsafe {
        GadgetClass::Set_Color_Scheme(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_118))
                [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                as *mut RemapControlType),
        )
    });
    return (retval);
}
static mut _scorepal_161: std::cell::LazyCell<[u8; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 12_u8, 13_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 255_u8, 252_u8,
        253_u8, 14_u8, 248_u8,
    ]
});
impl ScenarioClass {
    pub unsafe fn Set_Scenario_Name_2(
        this: *mut Self,
        mut scenario: i32,
        mut player: ScenarioPlayerEnum,
        mut dir: ScenarioDirEnum,
        mut var: ScenarioVarEnum,
    ) {
        (*this).Scenario = scenario;
        let mut c_player: libc::c_char = (0 as libc::c_char);
        let mut c_dir: libc::c_char = (0 as libc::c_char);
        let mut c_var: libc::c_char = (0 as libc::c_char);
        let mut i: ScenarioVarEnum = (0 as libc::c_char);
        let mut fname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        'switch: {
            match { (player as i32) } {
                __v if __v == (ScenarioPlayerEnum_SCEN_PLAYER_SPAIN as i32) => {
                    c_player =
                        (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_SPAIN) })).Prefix;
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerEnum_SCEN_PLAYER_GREECE as i32) => {
                    c_player =
                        (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_GREECE) }))
                            .Prefix;
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerEnum_SCEN_PLAYER_USSR as i32) => {
                    c_player =
                        (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_USSR) })).Prefix;
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerEnum_SCEN_PLAYER_JP as i32) => {
                    c_player =
                        (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_JP) })).Prefix;
                    break 'switch;
                }
                _ => {
                    c_player =
                        (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_MULTI1) }))
                            .Prefix;
                    break 'switch;
                }
            }
        };
        'switch: {
            match { (dir as i32) } {
                __v if __v == (ScenarioDirEnum_SCEN_DIR_EAST as i32) => {
                    c_dir = ('E' as libc::c_char);
                    break 'switch;
                }
                __v if __v == (ScenarioDirEnum_SCEN_DIR_WEST as i32) => {
                    c_dir = ('W' as libc::c_char);
                    break 'switch;
                }
                _ => {
                    c_dir = if (unsafe { Percent_Chance_128(50) }) {
                        ('W' as libc::c_char)
                    } else {
                        ('E' as libc::c_char)
                    };
                    break 'switch;
                }
            }
        };
        if ((var as i32) == (ScenarioVarEnum_SCEN_VAR_NONE as i32)) {
            i = ScenarioVarEnum_SCEN_VAR_FIRST;
            'loop_: while ((i as i32) < (ScenarioVarEnum_SCEN_VAR_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        sprintf_33(
                            fname.as_mut_ptr(),
                            c"SC%c%02d%c%c.INI".as_ptr(),
                            Box::new([
                                (c_player as i32).into(),
                                (scenario).into(),
                                (c_dir as i32).into(),
                                ((('A' as libc::c_char) as i32) + (i as i32)).into(),
                            ]),
                        )
                    });
                    if !({
                        let mut __tmp_21: CCFileClass = <CCFileClass>::zero_init();
                        (unsafe {
                            CCFileClass::Is_Available(
                                &mut (*{
                                    CCFileClass::construct_1(
                                        &raw mut __tmp_21,
                                        (fname.as_mut_ptr()).cast_const(),
                                    );
                                    &mut __tmp_21
                                }),
                            )
                        })
                    }) {
                        break 'loop_;
                    }
                }
                (unsafe {
                    let _n: *mut ScenarioVarEnum = &mut i;
                    operator_post_inc_127(_n, 0)
                });
            }
            if ((i as i32) == (ScenarioVarEnum_SCEN_VAR_FIRST as i32)) {
                c_var = ('X' as libc::c_char);
            } else {
                c_var = (((('A' as libc::c_char) as i32)
                    + (unsafe { Random_Pick_125(0, ((i as i32) - (1))) }))
                    as libc::c_char);
            }
        } else {
            'switch: {
                match { (var as i32) } {
                    __v if __v == (ScenarioVarEnum_SCEN_VAR_A as i32) => {
                        c_var = ('A' as libc::c_char);
                        break 'switch;
                    }
                    __v if __v == (ScenarioVarEnum_SCEN_VAR_B as i32) => {
                        c_var = ('B' as libc::c_char);
                        break 'switch;
                    }
                    __v if __v == (ScenarioVarEnum_SCEN_VAR_C as i32) => {
                        c_var = ('C' as libc::c_char);
                        break 'switch;
                    }
                    __v if __v == (ScenarioVarEnum_SCEN_VAR_D as i32) => {
                        c_var = ('D' as libc::c_char);
                        break 'switch;
                    }
                    _ => {
                        c_var = ('L' as libc::c_char);
                        break 'switch;
                    }
                }
            };
        }
        (unsafe {
            sprintf_33(
                (*this).ScenarioName.as_mut_ptr(),
                c"SC%c%02d%c%c.INI".as_ptr(),
                Box::new([
                    (c_player as i32).into(),
                    (scenario).into(),
                    (c_dir as i32).into(),
                    (c_var as i32).into(),
                ]),
            )
        });
    }
}
impl ScenarioClass {
    pub unsafe fn Set_Scenario_Name_3(this: *mut Self, mut name: *const libc::c_char) {
        if !((name).is_null()) {
            (unsafe {
                let ___dest: *mut libc::c_char = (*this).ScenarioName.as_mut_ptr();
                let ___n: usize = ::std::mem::size_of::<[libc::c_char; 512]>();
                strncpy_34(___dest, name, ___n)
            });
            (*this).ScenarioName[((((::std::mem::size_of::<[libc::c_char; 512]>() as usize)
                .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
                as usize)
                .wrapping_sub(1_usize))] = ('\0' as libc::c_char);
            let mut buf: [libc::c_char; 3] = [(0 as libc::c_char); 3];
            {
                let mut __tmp_22 = { (buf.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_23 = {
                    ((&mut (*this).ScenarioName[(3) as usize] as *mut libc::c_char)
                        as *const ::libc::c_void)
                };
                if 2_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_23, __tmp_22, 2_usize)
                }
                __tmp_22
            };
            buf[(2) as usize] = ('\0' as libc::c_char);
            (*this).Scenario = (unsafe { atoi_32((buf.as_mut_ptr()).cast_const()) });
        }
    }
}
pub unsafe fn Read_Scenario_INI_153(mut fname: *mut libc::c_char, mut _a1: bool) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_132)).postfix_inc();
    (unsafe { Clear_Scenario_152() });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        == (GameType_GAME_NORMAL as i32))
        || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).ScenarioIsOfficial)
    {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Scenario) == (1))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ScenarioName
                [(2) as usize] as i32)
                != (('A' as libc::c_char) as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_129)) = -1_i32;
        } else {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
                != (GameType_GAME_NORMAL as i32))
            {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Scenario) > (24)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_129)) = 2;
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_129)) = -1_i32;
                }
            } else {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Scenario) >= (20))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ScenarioName
                        [(2) as usize] as i32)
                        == (('A' as libc::c_char) as i32))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_129)) = 2;
                } else {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ScenarioName
                        [(2) as usize] as i32)
                        == (('U' as libc::c_char) as i32))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_129)) = 1;
                    } else {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ScenarioName
                            [(2) as usize] as i32)
                            == (('G' as libc::c_char) as i32))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_129)) = 0;
                        }
                    }
                }
            }
        }
        if !(unsafe {
            Force_CD_Available_52((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_129)))
        }) {
            (unsafe {
                Prog_End_51(
                    c"Read_Scenario_INI Force_CD_Available failed".as_ptr(),
                    true,
                )
            });
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_54)) {
                (unsafe { Emergency_Exit_53(1) });
            }
        }
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_129)) = -1_i32;
    }
    let mut ini: CCINIClass = <CCINIClass>::default();
    object_unsafe!(file, CCFileClass::construct_1((fname).cast_const()));
    let mut result: i32 = ((unsafe { CCINIClass::Load_3(&raw mut ini, &file, true) }) as i32);
    if ((result) == (0)) {
        (unsafe { GlyphX_Debug_Print_63(c"Failed to load scenario file".as_ptr()) });
        (unsafe { GlyphX_Debug_Print_63((fname).cast_const()) });
        return (false);
    }
    (unsafe { GlyphX_Debug_Print_63(c"Loaded scenario file".as_ptr()) });
    (unsafe { GlyphX_Debug_Print_64(&mut file) });
    if ((result) == (2)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ScenarioName[(2) as usize]
            as i32)
            != (('M' as libc::c_char) as i32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Scenario) >= (25))
        {
            (unsafe { GlyphX_Debug_Print_63(c"Scenario digest is wrong".as_ptr()) });
        }
    }
    (unsafe {
        RulesClass::General_2(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_42)),
        )
    });
    (unsafe {
        RulesClass::Recharge_3(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_42)),
        )
    });
    (unsafe {
        RulesClass::AI_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_42)),
        )
    });
    (unsafe {
        RulesClass::Powerups_5(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_42)),
        )
    });
    (unsafe {
        RulesClass::Land_Types_6(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_42)),
        )
    });
    (unsafe {
        RulesClass::Themes_7(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_42)),
        )
    });
    (unsafe {
        RulesClass::IQ_8(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_42)),
        )
    });
    (unsafe {
        RulesClass::Objects_9(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_42)),
        )
    });
    (unsafe {
        RulesClass::Difficulty_10(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_42)),
        )
    });
    {
        let mut iindex: i32 = 0;
        'loop_: while ((iindex)
            < (unsafe {
                HeapStub_InfantryTypeClass_ptr_::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_98)),
                )
            }))
        {
            'for_body: {
                let mut itype: *mut InfantryTypeClass = (unsafe {
                    HeapStub_InfantryTypeClass_ptr_::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_98)),
                        iindex,
                    )
                });
                if (*itype).IsCivilian {
                    (*itype).GraphicName[(0) as usize] = ('\0' as libc::c_char);
                }
            }
            iindex.postfix_inc();
        }
    }
    (unsafe {
        RulesClass::General_2(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Recharge_3(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::AI_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Powerups_5(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Land_Types_6(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Themes_7(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::IQ_8(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Objects_9(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Difficulty_10(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)),
            &mut ini,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            fixed::construct_5(&raw mut _arg0, 9, 10);
            assign_unsafe!(
                (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_ENGLAND,) })).ArmorBias =
                    _arg0
            )
        });
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            fixed::construct_5(&raw mut _arg0, 9, 10);
            assign_unsafe!(
                (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_FRANCE,) })).ROFBias =
                    _arg0
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).IsTGrowth =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_84)).IsTGrowth;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).IsTSpread =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_84)).IsTSpread;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_59)) = 0;
    let BASIC: *const libc::c_char = c"Basic".as_ptr();
    (unsafe {
        let _b: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
            .Description
            .as_mut_ptr();
        let _n: i32 = (::std::mem::size_of::<[libc::c_char; 44]>() as i32);
        INIClass::Get_String(
            &raw mut ini,
            BASIC,
            c"Name".as_ptr(),
            c"<none>".as_ptr(),
            _b,
            _n,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IntroMovie = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Intro".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IntroMovie,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BriefMovie = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Brief".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BriefMovie,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Win".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie2 = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Win2".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie2,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie3 = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Win3".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie3,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie4 = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Win4".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).WinMovie4,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).LoseMovie = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Lose".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).LoseMovie,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ActionMovie = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Action".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).ActionMovie,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsToCarryOver = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"ToCarryOver".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsToCarryOver != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsToInherit = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"ToInherit".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsToInherit != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsInheritTimer = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"TimerInherit".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsInheritTimer != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsEndOfGame = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"EndOfGame".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsEndOfGame != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsTanyaEvac = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"CivEvac".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsTanyaEvac != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).TransitTheme = (unsafe {
        CCINIClass::Get_ThemeType(&raw mut ini, BASIC, c"Theme".as_ptr(), ThemeType_THEME_NONE)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_74)) =
        (unsafe { INIClass::Get_Int(&raw mut ini, BASIC, c"NewINIFormat".as_ptr(), 0) });
    (unsafe {
        let mut _arg0: fixed = <fixed>::zero_init();
        (unsafe {
            let mut _d: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                &raw mut _d,
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverPercent,
            );
            INIClass::Get_Fixed(
                &raw mut ini,
                &raw mut _arg0,
                BASIC,
                c"CarryOverMoney".as_ptr(),
                &mut _d,
            )
        });
        assign_unsafe!(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverPercent = _arg0
        )
    });
    (unsafe {
        let mut _arg0: fixed = <fixed>::zero_init();
        (unsafe {
            Saturate_18(
                &raw mut _arg0,
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverPercent,
                1_u32,
            )
        });
        assign_unsafe!(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverPercent = _arg0
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverCap = (unsafe {
        INIClass::Get_Int(
            &raw mut ini,
            BASIC,
            c"CarryOverCap".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverCap,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsNoSpyPlane = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"NoSpyPlane".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsNoSpyPlane != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsSkipScore = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"SkipScore".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsSkipScore != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsOneTimeOnly = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"OneTimeOnly".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsOneTimeOnly != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsNoMapSel = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"SkipMapSelect".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsNoMapSel != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsTruckCrate = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"TruckCrate".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsTruckCrate != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsMoneyTiberium = ((unsafe {
        INIClass::Get_Bool(
            &raw mut ini,
            BASIC,
            c"FillSilos".as_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).IsMoneyTiberium != 0),
        )
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Percent = (unsafe {
        INIClass::Get_Int(
            &raw mut ini,
            BASIC,
            c"Percent".as_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Percent,
        )
    });
    (unsafe { HouseClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    (unsafe { TeamTypeClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    (unsafe { TriggerTypeClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    (unsafe {
        MapClass::Read_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
            &mut ini,
        )
    });
    (unsafe { Call_Back_50() });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)) = (unsafe {
            HouseClass::As_Pointer(
                (unsafe {
                    CCINIClass::Get_HousesType(
                        &raw mut ini,
                        BASIC,
                        c"Player".as_ptr(),
                        HousesType_HOUSE_GREECE,
                    )
                }),
            )
        });
        (unsafe {
            HouseClass::Assign_Handicap(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Difficulty,
            )
        });
        let mut carryover: i32 = 0_i32;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverCap) != (-1_i32)) {
            carryover = (if ((unsafe {
                let _lvalue: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverMoney;
                let _rvalue: *const fixed =
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverPercent;
                operator_mul_1(_lvalue, _rvalue)
            }) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .CarryOverCap))
            {
                (unsafe {
                    let _lvalue: i32 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverMoney;
                    let _rvalue: *const fixed =
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverPercent;
                    operator_mul_1(_lvalue, _rvalue)
                })
            } else {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverCap)
            });
        } else {
            carryover = (unsafe {
                let _lvalue: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverMoney;
                let _rvalue: *const fixed =
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CarryOverPercent;
                operator_mul_1(_lvalue, _rvalue)
            });
        }
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))).Credits += carryover;
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)))
            .Control
            .InitialCredits += carryover;
    } else {
        (unsafe { GlyphX_Assign_Houses_145() });
    }
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))).IsHuman = true;
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88))).IsPlayerControl = true;
    (unsafe { TerrainClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    (unsafe { UnitClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    (unsafe { AircraftClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    (unsafe { VesselClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    (unsafe { InfantryClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    (unsafe { BuildingClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    (unsafe {
        BaseRec::Read_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_81)),
            &mut ini,
        )
    });
    (unsafe { Call_Back_50() });
    (unsafe { OverlayClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    (unsafe { SmudgeClass::Read_INI(&mut ini) });
    (unsafe { Call_Back_50() });
    let mut mini: INIClass = <INIClass>::default();
    (unsafe {
        let mut _arg0: CCFileClass = <CCFileClass>::zero_init();
        CCFileClass::construct_1(&raw mut _arg0, c"MISSION.INI".as_ptr());
        INIClass::Load_3(&raw mut mini, &mut _arg0)
    });
    (unsafe {
        let _arg1: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
            .BriefingText
            .as_mut_ptr();
        let _arg2: i32 = (::std::mem::size_of::<[libc::c_char; 1024]>() as i32);
        INIClass::Get_TextBlock(&raw mut mini, (fname).cast_const(), _arg1, _arg2)
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).BriefingText[(0) as usize]
        as i32)
        == (('\0' as libc::c_char) as i32))
    {
        (unsafe {
            let _arg1: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                    .BriefingText
                    .as_mut_ptr();
            let _arg2: i32 = (::std::mem::size_of::<[libc::c_char; 1024]>() as i32);
            INIClass::Get_TextBlock(&raw mut ini, c"Briefing".as_ptr(), _arg1, _arg2)
        });
    }
    (unsafe {
        MapClass::Overpass(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)))
    });
    (unsafe { Call_Back_50() });
    if ((unsafe {
        _stricmp_86(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scmh8ea.ini".as_ptr(),
        )
    }) == (0))
    {
        (unsafe {
            CellClass::Override_Land_Type(
                &raw mut (*(unsafe {
                    MapClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                        9033_i16,
                    )
                })),
                LandType_LAND_ROCK,
            )
        });
    }
    if ((unsafe {
        _stricmp_86(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scm93ea.ini".as_ptr(),
        )
    }) == (0))
    {
        (unsafe {
            CellClass::Override_Land_Type(
                &raw mut (*(unsafe {
                    MapClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                        8482_i16,
                    )
                })),
                LandType_LAND_ROCK,
            )
        });
    }
    if ((unsafe {
        _stricmp_86(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scmh4ea.ini".as_ptr(),
        )
    }) == (0))
    {
        (unsafe {
            CellClass::Override_Land_Type(
                &raw mut (*(unsafe {
                    MapClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                        11937_i16,
                    )
                })),
                LandType_LAND_RIVER,
            )
        });
    }
    if ((unsafe {
        _stricmp_86(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scu13ea.ini".as_ptr(),
        )
    }) == (0))
    {
        let mut trigger: *mut TriggerTypeClass = (unsafe {
            HeapStub_TriggerTypeClass_ptr_::Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_97)),
                11,
            )
        });
        (unsafe {
            TriggerActionClass_TriggerRec::Set_Raw(&raw mut (*trigger).Action1.Trigger, 39)
        });
    }
    if ((unsafe {
        _stricmp_86(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scg05eb.ini".as_ptr(),
        )
    }) == (0))
    {
        let mut spy1_team: *mut TeamTypeClass =
            (unsafe { TeamTypeClass::From_Name(c"spy1".as_ptr()) });
        assert!(!((spy1_team).is_null()));
        (*spy1_team).MissionList[((*spy1_team).MissionCount) as usize].Mission =
            TMissionType_TMISSION_SET_GLOBAL;
        (*spy1_team).MissionList[((*spy1_team).MissionCount) as usize]
            .Data
            .Value = 16;
        (*spy1_team).MissionCount.postfix_inc();
        let mut los3_trigger: *mut TriggerTypeClass = {
            let __p: *mut TriggerTypeClass = Box::leak(Box::new(<TriggerTypeClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*los3_trigger).IsPersistant = (anon_110_VOLATILE != 0);
        (*los3_trigger).House = HousesType_HOUSE_GREECE;
        (*los3_trigger).EventControl = MPGameModeType_MULTI_AND;
        (*los3_trigger).ActionControl = MPGameModeType_MULTI_AND;
        (*los3_trigger).Event1.Event = TEventType_TEVENT_GLOBAL_SET;
        (*los3_trigger).Event1.Data.Value = 16;
        (*los3_trigger).Event2.Event = TEventType_TEVENT_ALL_DESTROYED;
        (*los3_trigger).Event2.Data.House = HousesType_HOUSE_GREECE;
        (*los3_trigger).Action1.Action = TActionType_TACTION_LOSE;
        (*los3_trigger).Action1.Data.Value = -255_i32;
        (*los3_trigger).Action2.Action = TActionType_TACTION_NONE;
        (*los3_trigger).Action2.Data.Value = -1_i32;
        let mut frc1_trigger: *mut TriggerTypeClass =
            (unsafe { TriggerTypeClass::From_Name(c"frc1".as_ptr()) });
        assert!(!((frc1_trigger).is_null()));
        (unsafe {
            TriggerActionClass_TriggerRec::operator_assign_2(
                &raw mut (*frc1_trigger).Action1.Trigger,
                los3_trigger,
            )
        });
    }
    if ((unsafe {
        _stricmp_86(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scg08ea.ini".as_ptr(),
        )
    }) == (0))
    {
        {
            let mut house: i32 = (HousesType_HOUSE_FIRST as i32);
            'loop_: while ((house) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut ptr: *mut HouseClass = (unsafe {
                        HeapStub_HouseClass_ptr_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_96)),
                            house,
                        )
                    });
                    if (!((ptr).is_null())) && ((*ptr).IsActive) {
                        if (((*(*ptr).Class).House as i32) == (HousesType_HOUSE_GREECE as i32))
                            || (((*(*ptr).Class).House as i32) == (HousesType_HOUSE_GERMANY as i32))
                        {
                            (unsafe {
                                HouseClass::Make_Ally_8(&raw mut (*ptr), HousesType_HOUSE_GERMANY)
                            });
                        }
                    }
                }
                house.prefix_inc();
            }
        }
    }
    if ((unsafe {
        _stricmp_86(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scg09ea.ini".as_ptr(),
        )
    }) == (0))
    {
        let mut spyd_trigger: *mut TriggerTypeClass =
            (unsafe { TriggerTypeClass::From_Name(c"Spyd".as_ptr()) });
        assert!(!((spyd_trigger).is_null()));
        let mut kos_trigger: *mut TriggerTypeClass = {
            let __p: *mut TriggerTypeClass = Box::leak(Box::new(<TriggerTypeClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*kos_trigger).IsPersistant = (*spyd_trigger).IsPersistant;
        (*kos_trigger).House = (*spyd_trigger).House;
        (*kos_trigger).EventControl = MPGameModeType_MULTI_LINKED;
        (*kos_trigger).ActionControl = MPGameModeType_MULTI_ONLY;
        (*kos_trigger).Event1.Event = (*spyd_trigger).Event1.Event;
        (*kos_trigger).Event1.Data = (*spyd_trigger).Event1.Data;
        (*kos_trigger).Event2.Event = TEventType_TEVENT_DESTROYED;
        (*kos_trigger).Event2.Data.Value = 0;
        (*kos_trigger).Action1.Action = TActionType_TACTION_SET_GLOBAL;
        (*kos_trigger).Action1.Data.Value = 22;
        (*kos_trigger).Action2.Action = TActionType_TACTION_SET_GLOBAL;
        (*kos_trigger).Action2.Data.Value = 23;
        (*spyd_trigger).Event1.Event = TEventType_TEVENT_GLOBAL_SET;
        (*spyd_trigger).Event1.Data.Value = 22;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    HeapStub_BuildingClass_ptr_::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_91)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        HeapStub_BuildingClass_ptr_::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_91)),
                            index,
                        )
                    });
                    if (unsafe { BuildingClass_TriggerPtr::Is_Valid(&raw mut (*building).Trigger) })
                        && (((*(unsafe {
                            BuildingClass_TriggerPtr::operator_arrow(&raw mut (*building).Trigger)
                        }))
                        .Class)
                            == (spyd_trigger))
                    {
                        (unsafe {
                            BuildingClass::Attach_Trigger(
                                &raw mut (*building),
                                (unsafe { Find_Or_Make_102(kos_trigger) }),
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
        let mut los3_trigger: *mut TriggerTypeClass = {
            let __p: *mut TriggerTypeClass = Box::leak(Box::new(<TriggerTypeClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*los3_trigger).IsPersistant = (*spyd_trigger).IsPersistant;
        (*los3_trigger).House = (*spyd_trigger).House;
        (*los3_trigger).EventControl = MPGameModeType_MULTI_AND;
        (*los3_trigger).ActionControl = MPGameModeType_MULTI_AND;
        (*los3_trigger).Event1.Event = TEventType_TEVENT_GLOBAL_SET;
        (*los3_trigger).Event1.Data.Value = 23;
        (*los3_trigger).Event2.Event = TEventType_TEVENT_GLOBAL_CLEAR;
        (*los3_trigger).Event2.Data.Value = 22;
        (*los3_trigger).Action1.Action = TActionType_TACTION_LOSE;
        (*los3_trigger).Action1.Data.Value = -255_i32;
        (*los3_trigger).Action2.Action = TActionType_TACTION_TEXT_TRIGGER;
        (*los3_trigger).Action2.Data.Value = 54;
    }
    if ((unsafe {
        _stricmp_86(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scu46ea.ini".as_ptr(),
        )
    }) == (0))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Waypoint[(20) as usize] =
            9915_i16;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Waypoint[(21) as usize] =
            9919_i16;
        (*(unsafe {
            MapClass::operator_index(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Waypoint[(20) as usize],
            )
        }))
        .IsWaypoint = 1;
        (*(unsafe {
            MapClass::operator_index(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Waypoint[(21) as usize],
            )
        }))
        .IsWaypoint = 1;
        let mut rnf1_team: *mut TeamTypeClass =
            (unsafe { TeamTypeClass::From_Name(c"rnf1".as_ptr()) });
        assert!(!((rnf1_team).is_null()));
        (*rnf1_team).MissionList[(0) as usize].Data.Value = 20;
        let mut rnf2_team: *mut TeamTypeClass =
            (unsafe { TeamTypeClass::From_Name(c"rnf2".as_ptr()) });
        assert!(!((rnf2_team).is_null()));
        (*rnf2_team).MissionList[(0) as usize].Data.Value = 21;
    }
    if ((unsafe {
        _stricmp_86(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scu42ea.ini".as_ptr(),
        )
    }) == (0))
    {
        (*(unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_PILLBOX) })).IsCaptureable =
            false;
    }
    if ((unsafe {
        _stricmp_86(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scu35ea.ini".as_ptr(),
        )
    }) == (0))
        || ((unsafe {
            _stricmp_86(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
                c"scu47ea.ini".as_ptr(),
            )
        }) == (0))
    {
        (*(unsafe {
            WeaponTypeClass::As_Pointer_3((unsafe { Weapon_From_Name_136(c"Sniper".as_ptr()) }))
        }))
        .Burst = 2;
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
            .Options
            .AIPlayers)
            + (unsafe {
                HeapStub_SessionPlayerPtr_ptr_::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Players,
                )
            }))
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).MaxPlayers))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_85)))
        {
            (unsafe { Remove_AI_Players_162() });
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_85)) {
            let mut save_init: i32 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_132));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_132)) = 0;
            (unsafe {
                Create_Units_163(
                    (unsafe {
                        INIClass::Get_Bool(
                            &raw mut ini,
                            c"Basic".as_ptr(),
                            c"Official".as_ptr(),
                            false,
                        )
                    }),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_132)) = save_init;
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
            .Options
            .Goodies
        {
            let mut count: i32 = (if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43))
                .CrateMinimum)
                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).NumPlayers))
            {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).CrateMinimum)
            } else {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).NumPlayers)
            });
            count = (if ((count)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).CrateMaximum))
            {
                (count)
            } else {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).CrateMaximum)
            });
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (count)) {
                    'for_body: {
                        (unsafe {
                            MapClass::Place_Random_Crate(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        }
    }
    (unsafe { Call_Back_50() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_132)).postfix_dec();
    return (true);
}
pub unsafe fn Write_Scenario_INI_164(mut fname: *mut libc::c_char) {
    fname = fname;
}
pub unsafe fn Assign_Houses_165() {
    let mut assigned: [i32; 8] = [0_i32; 8];
    let mut color_used: [i32; 8] = [0_i32; 8];
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut house: HousesType = (0 as libc::c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    let mut lowest_color: i32 = 0_i32;
    let mut index: i32 = 0_i32;
    let mut pref_house: HousesType = (0 as libc::c_char);
    let mut color: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (8)) {
        'for_body: {
            assigned[(i) as usize] = 0;
            color_used[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            HeapStub_SessionPlayerPtr_ptr_::Count(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Players,
            )
        }))
    {
        'for_body: {
            index = 0;
            lowest_color = 255;
            j = 0;
            'loop_: while ((j)
                < (unsafe {
                    HeapStub_SessionPlayerPtr_ptr_::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                            .Players,
                    )
                }))
            {
                'for_body: {
                    if (assigned[(j) as usize] != 0) {
                        break 'for_body;
                    }
                    if (((*(unsafe {
                        HeapStub_SessionPlayerPtr_ptr_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                                .Players,
                            j,
                        )
                    }))
                    .Player
                    .Color)
                        < (lowest_color))
                    {
                        lowest_color = (*(unsafe {
                            HeapStub_SessionPlayerPtr_ptr_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_116,
                                ))
                                .Players,
                                j,
                            )
                        }))
                        .Player
                        .Color;
                        index = j;
                    }
                }
                j.postfix_inc();
            }
            assigned[(index) as usize] = 1;
            color_used[((*(unsafe {
                HeapStub_SessionPlayerPtr_ptr_::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Players,
                    index,
                )
            }))
            .Player
            .Color) as usize] = 1;
            house = (((i) + (HousesType_HOUSE_MULTI1 as i32)) as HousesType);
            housep = (unsafe { HouseClass::As_Pointer(house) });
            {
                let mut __tmp_24 = { ((*housep).IniName.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_24 as *mut u8;
                for offset in 0..12_usize {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_24
            };
            (unsafe {
                strncpy_34(
                    (*housep).IniName.as_mut_ptr(),
                    ((*(unsafe {
                        HeapStub_SessionPlayerPtr_ptr_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                                .Players,
                            index,
                        )
                    }))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    (((12) - (1)) as usize),
                )
            });
            (*housep).IsHuman = true;
            (unsafe {
                let _arg0: PlayerColorType = (((*(unsafe {
                    HeapStub_SessionPlayerPtr_ptr_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                            .Players,
                        index,
                    )
                }))
                .Player
                .Color) as PlayerColorType);
                let _arg1: HousesType = (*(unsafe {
                    HeapStub_SessionPlayerPtr_ptr_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                            .Players,
                        index,
                    )
                }))
                .Player
                .House;
                let _arg2: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                    .Options
                    .Credits;
                HouseClass::Init_Data_11(&raw mut (*housep), _arg0, _arg1, _arg2)
            });
            if ((index) == (0)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)) = housep;
            }
            (*housep).Control.TechLevel =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _build_tech_41))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_140)) as usize];
            (unsafe {
                HouseClass::Assign_Handicap(
                    &raw mut (*housep),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Difficulty,
                )
            });
            (*(unsafe {
                HeapStub_SessionPlayerPtr_ptr_::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Players,
                    index,
                )
            }))
            .Player
            .ID = (house as i32);
        }
        i.postfix_inc();
    }
    i = (unsafe {
        HeapStub_SessionPlayerPtr_ptr_::Count(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Players,
        )
    });
    'loop_: while ((i)
        < ((unsafe {
            HeapStub_SessionPlayerPtr_ptr_::Count(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Players,
            )
        }) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
            .Options
            .AIPlayers)))
    {
        'for_body: {
            house = (((i) + (HousesType_HOUSE_MULTI1 as i32)) as HousesType);
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if (unsafe { Percent_Chance_128(50) }) {
                pref_house = HousesType_HOUSE_GREECE;
            } else {
                pref_house = HousesType_HOUSE_USSR;
            }
            'loop_: while true {
                color = (unsafe { Random_Pick_125(0, 7) });
                if ((color_used[(color) as usize]) == (false as i32)) {
                    break;
                }
            }
            color_used[(color) as usize] = (true as i32);
            (*housep).IsHuman = false;
            (*housep).IsStarted = true;
            (unsafe {
                strcpy_148(
                    (*housep).IniName.as_mut_ptr(),
                    (unsafe { Text_String_146(1003) }).cast_const(),
                )
            });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Type as i32)
                != (GameType_GAME_NORMAL as i32))
            {
                (*housep).IQ = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).MaxIQ;
            }
            (unsafe {
                HouseClass::Init_Data_11(
                    &raw mut (*housep),
                    ((color) as PlayerColorType),
                    pref_house,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                        .Options
                        .Credits,
                )
            });
            (*housep).Control.TechLevel =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _build_tech_41))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_140)) as usize];
            let mut difficulty: DiffType =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).CDifficulty;
            if (((unsafe {
                HeapStub_SessionPlayerPtr_ptr_::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Players,
                )
            }) > (1))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).IsCompEasyBonus))
                && ((difficulty as i32) > (DiffType_DIFF_EASY as i32))
            {
                difficulty = (((difficulty as i32) - (1)) as DiffType);
            }
            (unsafe { HouseClass::Assign_Handicap(&raw mut (*housep), difficulty) });
        }
        i.postfix_inc();
    }
    i = ((unsafe {
        HeapStub_SessionPlayerPtr_ptr_::Count(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Players,
        )
    }) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
        .Options
        .AIPlayers));
    'loop_: while ((i) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).MaxPlayers)) {
        'for_body: {
            house = (((i) + (HousesType_HOUSE_MULTI1 as i32)) as HousesType);
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !((housep).is_null()) {
                (*housep).IsDefeated = true;
            }
        }
        i.postfix_inc();
    }
}
pub unsafe fn Remove_AI_Players_162() {
    let mut i: i32 = 0_i32;
    let mut aicount: i32 = 0;
    let mut house: HousesType = (0 as libc::c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    i = 0;
    'loop_: while ((i) < (8)) {
        'for_body: {
            if ((i)
                >= (unsafe {
                    HeapStub_SessionPlayerPtr_ptr_::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                            .Players,
                    )
                }))
            {
                house = (((i) + (HousesType_HOUSE_MULTI1 as i32)) as HousesType);
                housep = (unsafe { HouseClass::As_Pointer(house) });
                if (((*housep).IsHuman as i32) == (false as i32)) {
                    (unsafe { HouseClass::Clobber_All(&raw mut (*housep)) });
                }
            }
        }
        i.postfix_inc();
    }
}
pub static mut ReserveInfantryIndex_166: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Reserve_Infantry_167() {
    if ((unsafe {
        HeapStub_InfantryClass_ptr_::Count(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_93)),
        )
    }) == (unsafe {
        HeapStub_InfantryClass_ptr_::Length(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_93)),
        )
    })) {
        {
            let __p = (unsafe {
                HeapStub_InfantryClass_ptr_::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_93)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReserveInfantryIndex_166)),
                )
            });
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReserveInfantryIndex_166)) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut ReserveInfantryIndex_166)) + (1))
                % (unsafe {
                    HeapStub_InfantryClass_ptr_::Length(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_93)),
                    )
                }));
    }
}
pub static mut ReserveUnitIndex_168: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Reserve_Unit_169() {
    if ((unsafe {
        HeapStub_UnitClass_ptr_::Count(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_92)),
        )
    }) == (unsafe {
        HeapStub_UnitClass_ptr_::Length(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_92)),
        )
    })) {
        {
            let __p = (unsafe {
                HeapStub_UnitClass_ptr_::Ptr(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_92)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReserveUnitIndex_168)),
                )
            });
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReserveUnitIndex_168)) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut ReserveUnitIndex_168)) + (1))
                % (unsafe {
                    HeapStub_UnitClass_ptr_::Length(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_92)),
                    )
                }));
    }
}
pub unsafe fn Create_Units_163(mut official: bool) {
    let mut tot_units: i32 = 0_i32;
    let mut tot_infantry: i32 = 0_i32;
    let mut centroid: i16 = 0_i16;
    let mut centerpt: i16 = 0_i16;
    let mut u_limit: i32 = 0;
    let mut i_limit: i32 = 0;
    let mut obj: *mut TechnoClass = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut scaleval: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReserveInfantryIndex_166)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReserveUnitIndex_168)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReserveUnitIndex_168))
    };
    i = 0;
    'loop_: while ((i as usize)
        < ((::std::mem::size_of::<[anon_170; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<anon_170>() as usize))))
    {
        'for_body: {
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)))
                .Control
                .TechLevel)
                >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut utable_171))[(i) as usize]
                    .MinLevel))
            {
                u_limit = ((i) + (1));
            }
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i as usize)
        < ((::std::mem::size_of::<[anon_173; 3]>() as usize)
            .wrapping_div((::std::mem::size_of::<anon_173>() as usize))))
    {
        'for_body: {
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)))
                .Control
                .TechLevel)
                >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut itable_174))[(i) as usize]
                    .MinLevel))
            {
                i_limit = ((i) + (1));
            }
        }
        i.postfix_inc();
    }
    tot_units = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
        .Options
        .UnitCount)
        * (2))
        / (3));
    if ((u_limit) == (0)) {
        tot_units = 0;
    }
    i = 0;
    'loop_: while ((i) < (u_limit)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut num_units_172))[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    j = 0;
    i = 0;
    'loop_: while ((i) < (tot_units)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut num_units_172))[(j) as usize]
                .postfix_inc();
            j.postfix_inc();
            if ((j) >= (u_limit)) {
                j = 0;
            }
        }
        i.postfix_inc();
    }
    tot_infantry = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
        .Options
        .UnitCount)
        - (tot_units));
    i = 0;
    'loop_: while ((i) < (i_limit)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut num_infantry_175))[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    j = 0;
    i = 0;
    'loop_: while ((i) < (tot_infantry)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut num_infantry_175))[(j) as usize]
                .postfix_inc();
            j.postfix_inc();
            if ((j) >= (i_limit)) {
                j = 0;
            }
        }
        i.postfix_inc();
    }
    let MAX_STORED_WAYPOINTS: u32 = 26_u32;
    let mut taken: [bool; 26] = [false; 26];
    let mut waypts: [i16; 26] = [0_i16; 26];
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_43)).MaxPlayers as usize)
            < ((::std::mem::size_of::<[i16; 26]>() as usize)
                .wrapping_div((::std::mem::size_of::<i16>() as usize))))
    );
    let mut num_waypts: i32 = 0;
    let mut look_for: i32 = (unsafe {
        HeapStub_SessionPlayerPtr_ptr_::Count(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).Players,
        )
    });
    {
        let mut waycount: i32 = 0;
        'loop_: while ((waycount) < (26)) {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Waypoint
                    [(waycount) as usize] as i32)
                    != (-1_i32))
                {
                    waypts[(num_waypts) as usize] =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_40)).Waypoint
                            [(waycount) as usize];
                    taken[(num_waypts) as usize] = false;
                    num_waypts.postfix_inc();
                    if ((num_waypts as u32) >= (MAX_STORED_WAYPOINTS)) {
                        break 'loop_;
                    }
                }
            }
            waycount.postfix_inc();
        }
    }
    let mut deficiency: i32 = ((look_for) - (num_waypts));
    if ((deficiency) > (0)) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (deficiency)) {
                'for_body: {
                    let mut trycell: i16 = (unsafe {
                        let _x: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117))
                            .MapCellX)
                            + (unsafe {
                                Random_Pick_125(
                                    0,
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117))
                                        .MapCellWidth)
                                        - (1)),
                                )
                            }));
                        let _y: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117))
                            .MapCellY)
                            + (unsafe {
                                Random_Pick_125(
                                    0,
                                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117))
                                        .MapCellHeight)
                                        - (1)),
                                )
                            }));
                        XY_Cell_38(_x, _y)
                    });
                    trycell = (unsafe {
                        MapClass::Nearby_Location_16(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                            trycell,
                            SpeedType_SPEED_TRACK,
                        )
                    });
                    waypts[(num_waypts) as usize] = trycell;
                    taken[(num_waypts) as usize] = false;
                    num_waypts.postfix_inc();
                }
                index.postfix_inc();
            }
        }
    }
    let mut numtaken: i32 = 0;
    {
        let mut house: HousesType = HousesType_HOUSE_MULTI1;
        'loop_: while ((house as i32)
            < ((HousesType_HOUSE_MULTI1 as i32)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116)).MaxPlayers)))
        {
            'for_body: {
                let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                if (hptr).is_null() {
                    break 'for_body;
                }
                if !(*std::cell::LazyCell::force_mut(&mut *&raw mut UseGlyphXStartLocations_143)) {
                    if ((numtaken) == (0)) {
                        let mut pick: i32 = (unsafe { Random_Pick_125(0, ((num_waypts) - (1))) });
                        centroid = waypts[(pick) as usize];
                        (*hptr).StartLocationOverride = pick;
                        taken[(pick) as usize] = true;
                        numtaken.postfix_inc();
                    } else {
                        let mut score: [i32; 26] = [0_i32; 26];
                        {
                            let mut __tmp_25 = { (score.as_mut_ptr() as *mut ::libc::c_void) };
                            let byte_0 = __tmp_25 as *mut u8;
                            for offset in 0..::std::mem::size_of::<[i32; 26]>() {
                                *byte_0.offset(offset as isize) =
                                    (('\0' as libc::c_char) as i32) as u8;
                            }
                            __tmp_25
                        };
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index) < (num_waypts)) {
                                'for_body: {
                                    if !(taken[(index) as usize]) {
                                        {
                                            let mut trypoint: i32 = 0;
                                            'loop_: while ((trypoint) < (num_waypts)) {
                                                'for_body: {
                                                    if taken[(trypoint) as usize] {
                                                        score[(index) as usize] += (unsafe {
                                                            let _a: i32 = ((unsafe {
                                                                Cell_Coord_39(
                                                                    waypts[(index) as usize],
                                                                )
                                                            })
                                                                as i32);
                                                            let _b: i32 = ((unsafe {
                                                                Cell_Coord_39(
                                                                    waypts[(trypoint) as usize],
                                                                )
                                                            })
                                                                as i32);
                                                            Distance_75(_a, _b)
                                                        });
                                                    }
                                                }
                                                trypoint.postfix_inc();
                                            }
                                        }
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                        let mut best: i32 = 0;
                        let mut bestvalue: i32 = 0;
                        {
                            let mut searchindex: i32 = 0;
                            'loop_: while ((searchindex) < (num_waypts)) {
                                'for_body: {
                                    if ((score[(searchindex) as usize]) > (bestvalue))
                                        || ((bestvalue) == (0))
                                    {
                                        bestvalue = score[(searchindex) as usize];
                                        best = searchindex;
                                    }
                                }
                                searchindex.postfix_inc();
                            }
                        }
                        centroid = waypts[(best) as usize];
                        (*hptr).StartLocationOverride = best;
                        taken[(best) as usize] = true;
                        numtaken.postfix_inc();
                    }
                } else {
                    centroid = waypts[((*hptr).StartLocationOverride) as usize];
                }
                (*hptr).Center = (unsafe { Cell_Coord_39(centroid) });
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_116))
                    .Options
                    .Bases
                    != 0)
                {
                    scaleval = 1;
                    (unsafe { Reserve_Unit_169() });
                    obj = {
                        let __p: *mut UnitClass = Box::leak(Box::new(<UnitClass>::zero_init()));
                        UnitClass::construct_4(__p, UnitType_UNIT_MCV, house);
                        __p
                    };
                    if !(unsafe {
                        ObjectClass::Unlimbo(
                            &raw mut (*obj),
                            (unsafe { Cell_Coord_39(centroid) }),
                            DirType_DIR_N,
                        )
                    }) {
                        if !((unsafe { Scan_Place_Object_176(obj, centroid) }) != 0) {
                            {
                                let __p = obj;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                            obj = std::ptr::null_mut();
                        }
                    }
                    if !((obj).is_null()) {
                        (*hptr).FlagHome = 0;
                        (*hptr).FlagLocation = 0;
                        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_84))
                            .IsCaptureTheFlag
                        {
                            (unsafe {
                                HouseClass::Flag_Attach(
                                    &raw mut (*hptr),
                                    (obj as *mut UnitClass),
                                    true,
                                )
                            });
                        }
                    }
                } else {
                    scaleval = 1;
                }
                i = 0;
                'loop_: while ((i) < (u_limit)) {
                    'for_body: {
                        centerpt = (unsafe { Clip_Scatter_177(centroid, 4) });
                        j = 0;
                        'loop_: while ((j)
                            < (((*std::cell::LazyCell::force_mut(&mut *&raw mut num_units_172))
                                [(i) as usize])
                                * (scaleval)))
                        {
                            'for_body: {
                                if (((*hptr).ActLike as i32) != (HousesType_HOUSE_USSR as i32))
                                    && (((*hptr).ActLike as i32)
                                        != (HousesType_HOUSE_UKRAINE as i32))
                                {
                                    k = 0;
                                    'loop_: while ((k) < (2)) {
                                        'for_body: {
                                            if (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut utable_171,
                                            ))[(i) as usize]
                                                .AllyType
                                                [(k) as usize]
                                                as i32)
                                                != (UnitType_UNIT_NONE as i32))
                                            {
                                                (unsafe { Reserve_Unit_169() });
                                                obj = {
                                                    let __p: *mut UnitClass = Box::leak(Box::new(
                                                        <UnitClass>::zero_init(),
                                                    ));
                                                    UnitClass::construct_4(
                                                        __p,
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut utable_171,
                                                        ))
                                                            [(i) as usize]
                                                            .AllyType
                                                            [(k) as usize],
                                                        house,
                                                    );
                                                    __p
                                                };
                                                if !((unsafe {
                                                    Scan_Place_Object_176(obj, centerpt)
                                                }) != 0)
                                                {
                                                    {
                                                        let __p = obj;
                                                        if !__p.is_null() {
                                                            ::std::mem::drop(Box::from_raw(__p))
                                                        }
                                                    };
                                                } else {
                                                    if !((*hptr).IsHuman) {
                                                        (unsafe {
                                                            TechnoClass::Set_Mission_1(
                                                                &raw mut (*obj),
                                                                MissionType_MISSION_GUARD_AREA,
                                                            )
                                                        });
                                                    } else {
                                                        (unsafe {
                                                            TechnoClass::Set_Mission_1(
                                                                &raw mut (*obj),
                                                                MissionType_MISSION_GUARD,
                                                            )
                                                        });
                                                    }
                                                }
                                            }
                                        }
                                        k.postfix_inc();
                                    }
                                } else {
                                    k = 0;
                                    'loop_: while ((k) < (2)) {
                                        'for_body: {
                                            if (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut utable_171,
                                            ))[(i) as usize]
                                                .SovietType
                                                [(k) as usize]
                                                as i32)
                                                != (UnitType_UNIT_NONE as i32))
                                            {
                                                (unsafe { Reserve_Unit_169() });
                                                obj = {
                                                    let __p: *mut UnitClass = Box::leak(Box::new(
                                                        <UnitClass>::zero_init(),
                                                    ));
                                                    UnitClass::construct_4(
                                                        __p,
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut utable_171,
                                                        ))
                                                            [(i) as usize]
                                                            .SovietType
                                                            [(k) as usize],
                                                        house,
                                                    );
                                                    __p
                                                };
                                                if !((unsafe {
                                                    Scan_Place_Object_176(obj, centerpt)
                                                }) != 0)
                                                {
                                                    {
                                                        let __p = obj;
                                                        if !__p.is_null() {
                                                            ::std::mem::drop(Box::from_raw(__p))
                                                        }
                                                    };
                                                } else {
                                                    if !((*hptr).IsHuman) {
                                                        (unsafe {
                                                            TechnoClass::Set_Mission_1(
                                                                &raw mut (*obj),
                                                                MissionType_MISSION_GUARD_AREA,
                                                            )
                                                        });
                                                    } else {
                                                        (unsafe {
                                                            TechnoClass::Set_Mission_1(
                                                                &raw mut (*obj),
                                                                MissionType_MISSION_GUARD,
                                                            )
                                                        });
                                                    }
                                                }
                                            }
                                        }
                                        k.postfix_inc();
                                    }
                                }
                            }
                            j.postfix_inc();
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i) < (i_limit)) {
                    'for_body: {
                        centerpt = (unsafe { Clip_Scatter_177(centroid, 4) });
                        j = 0;
                        'loop_: while ((j)
                            < (((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut num_infantry_175,
                            ))[(i) as usize])
                                * (scaleval)))
                        {
                            'for_body: {
                                if (((*hptr).ActLike as i32) != (HousesType_HOUSE_USSR as i32))
                                    && (((*hptr).ActLike as i32)
                                        != (HousesType_HOUSE_UKRAINE as i32))
                                {
                                    k = 0;
                                    'loop_: while ((k)
                                        < ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut itable_174,
                                        ))[(i) as usize]
                                            .AllyCount))
                                    {
                                        'for_body: {
                                            (unsafe { Reserve_Infantry_167() });
                                            obj = {
                                                let __p: *mut InfantryClass = Box::leak(Box::new(
                                                    <InfantryClass>::zero_init(),
                                                ));
                                                InfantryClass::construct_3(
                                                    __p,
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut itable_174,
                                                    ))
                                                        [(i) as usize]
                                                        .AllyType,
                                                    house,
                                                );
                                                __p
                                            };
                                            if !((unsafe { Scan_Place_Object_176(obj, centerpt) })
                                                != 0)
                                            {
                                                {
                                                    let __p = obj;
                                                    if !__p.is_null() {
                                                        ::std::mem::drop(Box::from_raw(__p))
                                                    }
                                                };
                                            } else {
                                                if !((*hptr).IsHuman) {
                                                    (unsafe {
                                                        TechnoClass::Set_Mission_1(
                                                            &raw mut (*obj),
                                                            MissionType_MISSION_GUARD_AREA,
                                                        )
                                                    });
                                                } else {
                                                    (unsafe {
                                                        TechnoClass::Set_Mission_1(
                                                            &raw mut (*obj),
                                                            MissionType_MISSION_GUARD,
                                                        )
                                                    });
                                                }
                                            }
                                        }
                                        k.postfix_inc();
                                    }
                                } else {
                                    k = 0;
                                    'loop_: while ((k)
                                        < ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut itable_174,
                                        ))[(i) as usize]
                                            .SovietCount))
                                    {
                                        'for_body: {
                                            (unsafe { Reserve_Infantry_167() });
                                            obj = {
                                                let __p: *mut InfantryClass = Box::leak(Box::new(
                                                    <InfantryClass>::zero_init(),
                                                ));
                                                InfantryClass::construct_3(
                                                    __p,
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut itable_174,
                                                    ))
                                                        [(i) as usize]
                                                        .SovietType,
                                                    house,
                                                );
                                                __p
                                            };
                                            if !((unsafe { Scan_Place_Object_176(obj, centerpt) })
                                                != 0)
                                            {
                                                {
                                                    let __p = obj;
                                                    if !__p.is_null() {
                                                        ::std::mem::drop(Box::from_raw(__p))
                                                    }
                                                };
                                            } else {
                                                if !((*hptr).IsHuman) {
                                                    (unsafe {
                                                        TechnoClass::Set_Mission_1(
                                                            &raw mut (*obj),
                                                            MissionType_MISSION_GUARD_AREA,
                                                        )
                                                    });
                                                } else {
                                                    (unsafe {
                                                        TechnoClass::Set_Mission_1(
                                                            &raw mut (*obj),
                                                            MissionType_MISSION_GUARD,
                                                        )
                                                    });
                                                }
                                            }
                                        }
                                        k.postfix_inc();
                                    }
                                }
                            }
                            j.postfix_inc();
                        }
                    }
                    i.postfix_inc();
                }
            }
            (unsafe {
                let _h: *mut HousesType = &mut house;
                operator_post_inc_106(_h, 0)
            });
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
pub struct anon_170 {
    pub MinLevel: i32,
    pub AllyType: [UnitType; 2],
    pub SovietType: [UnitType; 2],
}
static mut utable_171: std::cell::LazyCell<[anon_170; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        anon_170 {
            MinLevel: 4,
            AllyType: [UnitType_UNIT_MTANK2, UnitType_UNIT_LTANK],
            SovietType: [UnitType_UNIT_MTANK, UnitType_UNIT_NONE],
        },
        anon_170 {
            MinLevel: 5,
            AllyType: [UnitType_UNIT_APC, UnitType_UNIT_NONE],
            SovietType: [UnitType_UNIT_V2_LAUNCHER, UnitType_UNIT_NONE],
        },
        anon_170 {
            MinLevel: 8,
            AllyType: [UnitType_UNIT_ARTY, UnitType_UNIT_JEEP],
            SovietType: [UnitType_UNIT_MTANK, UnitType_UNIT_NONE],
        },
        anon_170 {
            MinLevel: 10,
            AllyType: [UnitType_UNIT_MTANK2, UnitType_UNIT_MTANK2],
            SovietType: [UnitType_UNIT_HTANK, UnitType_UNIT_NONE],
        },
    ]
});
static mut num_units_172: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 4] });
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
pub struct anon_173 {
    pub MinLevel: i32,
    pub AllyCount: i32,
    pub AllyType: InfantryType,
    pub SovietCount: i32,
    pub SovietType: InfantryType,
}
static mut itable_174: std::cell::LazyCell<[anon_173; 3]> = std::cell::LazyCell::new(|| unsafe {
    [
        anon_173 {
            MinLevel: 0,
            AllyCount: 1,
            AllyType: InfantryType_INFANTRY_E1,
            SovietCount: 1,
            SovietType: InfantryType_INFANTRY_E1,
        },
        anon_173 {
            MinLevel: 2,
            AllyCount: 1,
            AllyType: InfantryType_INFANTRY_E3,
            SovietCount: 1,
            SovietType: InfantryType_INFANTRY_E2,
        },
        anon_173 {
            MinLevel: 4,
            AllyCount: 1,
            AllyType: InfantryType_INFANTRY_E3,
            SovietCount: 1,
            SovietType: InfantryType_INFANTRY_E4,
        },
    ]
});
static mut num_infantry_175: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 3] });
pub unsafe fn Scan_Place_Object_176(mut obj: *mut ObjectClass, mut cell: i16) -> i32 {
    let mut dist: i32 = 0_i32;
    let mut rot: FacingType = (0 as libc::c_char);
    let mut fcounter: FacingType = (0 as libc::c_char);
    let mut tryval: i32 = 0_i32;
    let mut newcell: i16 = 0_i16;
    let mut techno: *mut TechnoClass = std::ptr::null_mut();
    let mut skipit: i32 = 0_i32;
    if (unsafe {
        MapClass::In_Radar(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
            cell,
        )
    }) {
        techno = (unsafe {
            CellClass::Cell_Techno(
                &raw mut (*(unsafe {
                    MapClass::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)),
                        cell,
                    )
                })),
            )
        });
        if (!(!(techno).is_null()))
            || (((unsafe { ObjectClass::What_Am_I(&raw mut (*techno)) })
                == (RTTIType_RTTI_INFANTRY as i32))
                && ((unsafe { ObjectClass::What_Am_I(&raw mut (*obj)) })
                    == (RTTIType_RTTI_INFANTRY as i32)))
        {
            if (unsafe {
                ObjectClass::Unlimbo(
                    &raw mut (*obj),
                    (unsafe { Cell_Coord_39(cell) }),
                    DirType_DIR_N,
                )
            }) {
                return ((true) as i32);
            }
        }
    }
    dist = 1;
    'loop_: while ((dist) < (32)) {
        'for_body: {
            rot = (unsafe { Random_Pick_126(FacingType_FACING_N, FacingType_FACING_NW) });
            tryval = 0;
            'loop_: while ((tryval) < (2)) {
                'for_body: {
                    fcounter = FacingType_FACING_N;
                    'loop_: while ((fcounter as i32) <= (FacingType_FACING_NW as i32)) {
                        'for_body: {
                            skipit = (false as i32);
                            newcell = (unsafe { Clip_Move_178(cell, rot, dist) });
                            if ((tryval) > (0)) {
                                newcell = (unsafe { Clip_Scatter_177(newcell, 1) });
                            }
                            if ((newcell as i32) == (cell as i32)) {
                                skipit = (true as i32);
                            }
                            if !(skipit != 0) {
                                techno = (unsafe {
                                    CellClass::Cell_Techno(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_117,
                                                )),
                                                newcell,
                                            )
                                        })),
                                    )
                                });
                                if (!(!(techno).is_null()))
                                    || (((unsafe { ObjectClass::What_Am_I(&raw mut (*techno)) })
                                        == (RTTIType_RTTI_INFANTRY as i32))
                                        && ((unsafe { ObjectClass::What_Am_I(&raw mut (*obj)) })
                                            == (RTTIType_RTTI_INFANTRY as i32)))
                                {
                                    if (unsafe {
                                        ObjectClass::Unlimbo(
                                            &raw mut (*obj),
                                            (unsafe { Cell_Coord_39(newcell) }),
                                            DirType_DIR_N,
                                        )
                                    }) {
                                        return ((true) as i32);
                                    }
                                }
                            }
                            (unsafe {
                                let _f: *mut FacingType = &mut rot;
                                operator_post_inc_119(_f, 0)
                            });
                            if ((rot as i32) > (FacingType_FACING_NW as i32)) {
                                rot = FacingType_FACING_N;
                            }
                        }
                        (unsafe {
                            let _f: *mut FacingType = &mut fcounter;
                            operator_post_inc_119(_f, 0)
                        });
                    }
                }
                tryval.postfix_inc();
            }
        }
        dist.postfix_inc();
    }
    return ((false) as i32);
}
pub unsafe fn Clip_Scatter_177(mut cell: i16, mut maxdist: i32) -> i16 {
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut xdist: i32 = 0_i32;
    let mut ydist: i32 = 0_i32;
    let mut xmin: i32 = 0_i32;
    let mut xmax: i32 = 0_i32;
    let mut ymin: i32 = 0_i32;
    let mut ymax: i32 = 0_i32;
    x = (unsafe { Cell_X_36(cell) });
    y = (unsafe { Cell_Y_37(cell) });
    xmin = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellX;
    xmax =
        (((xmin) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellWidth)) - (1));
    ymin = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellY;
    ymax = (((ymin) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellHeight))
        - (1));
    xdist = (unsafe { Random_Pick_125(0, maxdist) });
    if (unsafe { Percent_Chance_128(50) }) {
        x += xdist;
        if ((x) > (xmax)) {
            x = xmax;
        }
    } else {
        x -= xdist;
        if ((x) < (xmin)) {
            x = xmin;
        }
    }
    ydist = (unsafe { Random_Pick_125(0, maxdist) });
    if (unsafe { Percent_Chance_128(50) }) {
        y += ydist;
        if ((y) > (ymax)) {
            y = ymax;
        }
    } else {
        y -= ydist;
        if ((y) < (ymin)) {
            y = ymin;
        }
    }
    return (unsafe { XY_Cell_38(x, y) });
}
pub unsafe fn Clip_Move_178(mut cell: i16, mut facing: FacingType, mut dist: i32) -> i16 {
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut xmin: i32 = 0_i32;
    let mut xmax: i32 = 0_i32;
    let mut ymin: i32 = 0_i32;
    let mut ymax: i32 = 0_i32;
    x = (unsafe { Cell_X_36(cell) });
    y = (unsafe { Cell_Y_37(cell) });
    xmin = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellX;
    xmax =
        (((xmin) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellWidth)) - (1));
    ymin = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellY;
    ymax = (((ymin) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_117)).MapCellHeight))
        - (1));
    'switch: {
        match { (facing as i32) } {
            __v if __v == (FacingType_FACING_N as i32) => {
                y -= dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_NE as i32) => {
                x += dist;
                y -= dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_E as i32) => {
                x += dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_SE as i32) => {
                x += dist;
                y += dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_S as i32) => {
                y += dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_SW as i32) => {
                x -= dist;
                y += dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_W as i32) => {
                x -= dist;
                break 'switch;
            }
            __v if __v == (FacingType_FACING_NW as i32) => {
                x -= dist;
                y -= dist;
                break 'switch;
            }
            _ => {}
        }
    };
    if ((x) > (xmax)) {
        x = xmax;
    }
    if ((x) < (xmin)) {
        x = xmin;
    }
    if ((y) > (ymax)) {
        y = ymax;
    }
    if ((y) < (ymin)) {
        y = ymin;
    }
    return (unsafe { XY_Cell_38(x, y) });
}
pub unsafe fn Disect_Scenario_Name_179(
    mut name: *const libc::c_char,
    scenario: *mut i32,
    player: *mut ScenarioPlayerEnum,
    dir: *mut ScenarioDirEnum,
    var: *mut ScenarioVarEnum,
) {
    if (name).is_null() {
        return;
    }
    let mut buf: [libc::c_char; 3] = [(0 as libc::c_char); 3];
    {
        let mut __tmp_26 = { (buf.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_27 =
            { ((&(*name.offset((3) as isize)) as *const libc::c_char) as *const ::libc::c_void) };
        if 2_usize != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_27, __tmp_26, 2_usize)
        }
        __tmp_26
    };
    buf[(2) as usize] = ('\0' as libc::c_char);
    (*scenario) = (unsafe { atoi_32((buf.as_mut_ptr()).cast_const()) });
    (*player) = ScenarioPlayerEnum_SCEN_PLAYER_GREECE;
    if (((*name.offset((2) as isize)) as i32)
        == ((*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_SPAIN) })).Prefix as i32))
    {
        (*player) = ScenarioPlayerEnum_SCEN_PLAYER_SPAIN;
    }
    if (((*name.offset((2) as isize)) as i32)
        == ((*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_GREECE) })).Prefix as i32))
    {
        (*player) = ScenarioPlayerEnum_SCEN_PLAYER_GREECE;
    }
    if (((*name.offset((2) as isize)) as i32)
        == ((*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_USSR) })).Prefix as i32))
    {
        (*player) = ScenarioPlayerEnum_SCEN_PLAYER_USSR;
    }
    (*dir) = ScenarioDirEnum_SCEN_DIR_EAST;
    if (((*name.offset((5) as isize)) as i32) == (('E' as libc::c_char) as i32)) {
        (*dir) = ScenarioDirEnum_SCEN_DIR_EAST;
    } else {
        (*dir) = ScenarioDirEnum_SCEN_DIR_WEST;
    }
    (*var) = ScenarioVarEnum_SCEN_VAR_A;
    (*var) = (((((*name.offset((6) as isize)) as i32) - (('A' as libc::c_char) as i32))
        + (ScenarioVarEnum_SCEN_VAR_A as i32)) as ScenarioVarEnum);
}
impl DefaultConstructibleUnsafe for CDTimerClass_FrameTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CDTimerClass_FrameTimerClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TTimerClass_FrameTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TTimerClass_FrameTimerClass_::default_constructor is never defined")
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
    std::cell::LazyCell::force(&*&raw const OriginalPalette_112);
    std::cell::LazyCell::force(&*&raw const GamePalette_113);
    std::cell::LazyCell::force(&*&raw const Options_114);
    std::cell::LazyCell::force(&*&raw const Theme_115);
    std::cell::LazyCell::force(&*&raw const Session_116);
    std::cell::LazyCell::force(&*&raw const Map_117);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_118);
    std::cell::LazyCell::force(&*&raw const Triggers_111);
    std::cell::LazyCell::force(&*&raw const Sidebar_109);
    std::cell::LazyCell::force(&*&raw const RequiredCD_129);
    std::cell::LazyCell::force(&*&raw const IsTanyaDead_130);
    std::cell::LazyCell::force(&*&raw const SaveTanya_131);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_132);
    std::cell::LazyCell::force(&*&raw const PreserveVQAScreen_141);
    std::cell::LazyCell::force(&*&raw const SpawnedFromWChat_142);
    std::cell::LazyCell::force(&*&raw const UseGlyphXStartLocations_143);
    std::cell::LazyCell::force(&*&raw const Scen_40);
    std::cell::LazyCell::force(&*&raw const RuleINI_42);
    std::cell::LazyCell::force(&*&raw const Rule_43);
    std::cell::LazyCell::force(&*&raw const VisiblePage_44);
    std::cell::LazyCell::force(&*&raw const HidPage_45);
    std::cell::LazyCell::force(&*&raw const SeenPage_46);
    std::cell::LazyCell::force(&*&raw const SeenBuff_47);
    std::cell::LazyCell::force(&*&raw const BlackPalette_48);
    std::cell::LazyCell::force(&*&raw const Keyboard_49);
    std::cell::LazyCell::force(&*&raw const GameActive_55);
    std::cell::LazyCell::force(&*&raw const FontHeight_56);
    std::cell::LazyCell::force(&*&raw const FontYSpacing_57);
    std::cell::LazyCell::force(&*&raw const CountDownTimer_58);
    std::cell::LazyCell::force(&*&raw const ScenarioCRC_59);
    std::cell::LazyCell::force(&*&raw const VQName_60);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_88);
    std::cell::LazyCell::force(&*&raw const Buildings_91);
    std::cell::LazyCell::force(&*&raw const Units_92);
    std::cell::LazyCell::force(&*&raw const Infantry_93);
    std::cell::LazyCell::force(&*&raw const Vessels_94);
    std::cell::LazyCell::force(&*&raw const Aircraft_95);
    std::cell::LazyCell::force(&*&raw const Houses_96);
    std::cell::LazyCell::force(&*&raw const TriggerTypes_97);
    std::cell::LazyCell::force(&*&raw const InfantryTypes_98);
    std::cell::LazyCell::force(&*&raw const MapTriggers_99);
    std::cell::LazyCell::force(&*&raw const LogicTriggers_100);
    std::cell::LazyCell::force(&*&raw const HouseTriggers_101);
    std::cell::LazyCell::force(&*&raw const Carryover_103);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_79);
    std::cell::LazyCell::force(&*&raw const Score_80);
    std::cell::LazyCell::force(&*&raw const Base_81);
    std::cell::LazyCell::force(&*&raw const Logic_82);
    std::cell::LazyCell::force(&*&raw const CurrentObject_83);
    std::cell::LazyCell::force(&*&raw const Special_84);
    std::cell::LazyCell::force(&*&raw const Debug_Map_85);
    std::cell::LazyCell::force(&*&raw const _ShapeBuffer_139);
    std::cell::LazyCell::force(&*&raw const BuildLevel_140);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_54);
    std::cell::LazyCell::force(&*&raw const NewINIFormat_74);
    std::cell::LazyCell::force(&*&raw const _build_tech_41);
    std::cell::LazyCell::force(&*&raw const ReserveInfantryIndex_166);
    std::cell::LazyCell::force(&*&raw const ReserveUnitIndex_168);
}
