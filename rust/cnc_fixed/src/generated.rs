use std::ffi::{c_char};
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_0_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_0_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_0_SyncCell<T> {}

unsafe fn __static_init_PRECISION_0() -> PRECISION_0_SyncCell<u32> {
    PRECISION_0_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_0: std::sync::OnceLock<PRECISION_0_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get() -> &'static u32 {
    &PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get_mut() -> &'static mut u32 {
    let cell = PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() });
    &mut (*(cell as *const PRECISION_0_SyncCell<u32> as *mut PRECISION_0_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_1(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_1: fixed = std::mem::zeroed();
        let mut __tmp_0: fixed = std::mem::zeroed();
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
        let mut __tmp_3: fixed = std::mem::zeroed();
        let mut __tmp_2: fixed = std::mem::zeroed();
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
        let mut __tmp_5: fixed = std::mem::zeroed();
        let mut __tmp_4: fixed = std::mem::zeroed();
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
        let mut __tmp_7: fixed = std::mem::zeroed();
        let mut __tmp_6: fixed = std::mem::zeroed();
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
        let mut __tmp_8: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_8, lvalue);
                    &mut __tmp_8
                })) < ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_gt_6(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_9: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_9, lvalue);
                    &mut __tmp_9
                })) > ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_le_7(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_10: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_10, lvalue);
                    &mut __tmp_10
                })) <= ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_ge_8(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_11: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_11, lvalue);
                    &mut __tmp_11
                })) >= ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_eq_9(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_12: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_12, lvalue);
                    &mut __tmp_12
                })) == ((*(rvalue)))
        })
    };
}
pub unsafe fn operator_ne_10(mut lvalue: u32, rvalue: *const fixed) -> bool {
    return {
        let mut __tmp_13: fixed = std::mem::zeroed();
        (unsafe {
            ((*{
                    fixed::construct_2(&raw mut __tmp_13, lvalue);
                    &mut __tmp_13
                })) != ((*(rvalue)))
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
pub unsafe fn Round_Up_15(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Up(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Round_Down_16(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round_Down(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Round_17(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Round(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Saturate_18(__return: *mut fixed, mut value: *const fixed, mut capvalue: u32) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Saturate_43(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Saturate_19(__return: *mut fixed, mut value: *const fixed, capvalue: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Saturate_44(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Sub_Saturate_20(__return: *mut fixed, mut value: *const fixed, mut capvalue: u32) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Sub_Saturate_45(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Sub_Saturate_21(__return: *mut fixed, mut value: *const fixed, capvalue: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Sub_Saturate_46(&raw mut temp, capvalue) });
    std::ptr::write(__return, temp);;
    return;
}
pub unsafe fn Inverse_22(__return: *mut fixed, mut value: *const fixed) {
    let mut temp: fixed = unsafe { std::ptr::read(value) };
    (unsafe { fixed::Inverse(&raw mut temp) });
    std::ptr::write(__return, temp);;
    return;
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_29 {
    pub Fraction: u16,
    pub Whole: u16,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
                ((*PRECISION_0_get_mut()) as u64),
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
            / (((*PRECISION_0_get_mut()) << (1)) as f32));
        (*this).Data.Composite.Fraction = ((((value) - (((value as u16) as i32) as f32))
            * ((*PRECISION_0_get_mut()) as f32))
            as u16);
        (*this).Data.Composite.Whole = (value as u16);
    }
pub unsafe fn construct_4(this: *mut Self, mut ascii: *const c_char) {
        (&raw mut (*this).Data).write(<anon_28>::default());
        if (ascii).is_null() {
            (*this).Data.Raw = 0_u32;
            return;
        }
        let mut wholepart: *const c_char = ascii;
        'loop_: while ((unsafe { cnc_isspace(((*ascii) as i32)) }) != 0) {
            ascii.postfix_inc();
        }
        let mut tptr: *const c_char = ascii;
        'loop_: while ((unsafe { cnc_isdigit(((*tptr) as i32)) }) != 0) {
            tptr.postfix_inc();
        }
        if (((*tptr) as i32) == (('%' as c_char) as i32)) {
            (*this).Data.Raw = (((((unsafe { cnc_atoi(ascii) }) as u64).wrapping_mul(
                ((*PRECISION_0_get_mut()) as u64),
            ))
            .wrapping_div((100_u64 as u64))) as u32);
        } else {
            (*this).Data.Composite.Whole = {
                (*this).Data.Composite.Fraction = 0_u16;
                (*this).Data.Composite.Fraction
            };
            if (!(wholepart).is_null()) && (((*wholepart) as i32) != (('.' as c_char) as i32))
            {
                (*this).Data.Composite.Whole = ((unsafe { cnc_atoi(wholepart) }) as u16);
            }
            let mut fracpart: *const c_char =
                (cnc_strchr(ascii, (('.' as c_char) as i32)) as *const c_char);
            if !(fracpart).is_null() {
                fracpart.postfix_inc();
            }
            if !(fracpart).is_null() {
                let mut frac: u32 = ((unsafe { cnc_atoi(fracpart) }) as u32);
                let mut len: i32 = 0;
                let mut base: u32 = 1_u32;
                let mut fptr: *const c_char = fracpart;
                'loop_: while ((unsafe { cnc_isdigit(((*fptr) as i32)) }) != 0) {
                    fptr.postfix_inc();
                    len.postfix_inc();
                    base = (base).wrapping_mul((10_u32 as u32));
                }
                (*this).Data.Composite.Fraction = ((((frac as u64).wrapping_mul(
                    ((*PRECISION_0_get_mut()) as u64),
                ))
                .wrapping_div((base as u64)))
                    as u16);
            }
        }
    }
pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*PRECISION_0_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_0_get_mut()) as u64)))
            as u32);
    }
pub unsafe fn operator_mul_assign_9(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = (((((*this).Data.Raw as u64).wrapping_mul(((*rvalue).Data.Raw as u64)))
            .wrapping_div(((*PRECISION_0_get_mut()) as u64)))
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
                != (*PRECISION_0_get_mut()))
        {
            (*this).Data.Raw = ((((((*this).Data.Raw as u64).wrapping_mul(
                ((*PRECISION_0_get_mut()) as u64),
            ))
            .wrapping_add(
                (((*PRECISION_0_get_mut()) >> (1)) as u64),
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
            let mut __tmp_14: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_mul_assign_9(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_14, 1);;
                            &mut __tmp_14
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_mul_16(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_15: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_mul_assign_10(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_15, 1);;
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
            let mut __tmp_16: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_div_assign_11(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_16, 1);;
                            &mut __tmp_16
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_div_18(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_17: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_div_assign_12(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_17, 1);;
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
            let mut __tmp_18: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_add_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_18, 1);;
                            &mut __tmp_18
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_add_20(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_19: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_add_assign(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_19, 1);;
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
            let mut __tmp_20: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_sub_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_20, 1);;
                            &mut __tmp_20
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_sub_22(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_21: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_sub_assign(
                            &mut (*{
                                std::ptr::copy(this, &raw mut __tmp_21, 1);;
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
        (*this).Data.Raw = (*this).Data.Raw.wrapping_shr(rvalue);
        return &mut (*this);
    }
pub unsafe fn operator_shl_assign(this: *mut Self, mut rvalue: u32) -> *mut fixed {
        (*this).Data.Raw = (*this).Data.Raw.wrapping_shl(rvalue);
        return &mut (*this);
    }
pub unsafe fn operator_shr(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_22: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_shr_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_22, 1);;
                            &mut __tmp_22
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_shl(this: *const Self, __return: *mut fixed, mut rvalue: u32) {
        {
            let mut __tmp_23: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_shl_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_23, 1);;
                            &mut __tmp_23
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
pub unsafe fn operator_not(this: *const Self) -> bool {
        return (((*this).Data.Raw) == (0_u32));
    }
pub unsafe fn operator_lt_34(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            < ((rvalue as u32)
                .wrapping_mul((*PRECISION_0_get_mut()))));
    }
pub unsafe fn operator_gt_35(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            > ((rvalue as u32)
                .wrapping_mul((*PRECISION_0_get_mut()))));
    }
pub unsafe fn operator_le_36(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            <= ((rvalue as u32)
                .wrapping_mul((*PRECISION_0_get_mut()))));
    }
pub unsafe fn operator_ge_37(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            >= ((rvalue as u32)
                .wrapping_mul((*PRECISION_0_get_mut()))));
    }
pub unsafe fn operator_eq_38(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            == ((rvalue as u32)
                .wrapping_mul((*PRECISION_0_get_mut()))));
    }
pub unsafe fn operator_ne_39(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Data.Raw)
            != ((rvalue as u32)
                .wrapping_mul((*PRECISION_0_get_mut()))));
    }
pub unsafe fn Round_Up(this: *mut Self) {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_add(
            (((*PRECISION_0_get_mut())
                .wrapping_sub((1_u32 as u32))) as u32),
        );
        (*this).Data.Composite.Fraction = 0_u16;
    }
pub unsafe fn Round_Down(this: *mut Self) {
        (*this).Data.Composite.Fraction = 0_u16;
    }
pub unsafe fn Round(this: *mut Self) {
        if (((*this).Data.Composite.Fraction as u32)
            >= ((*PRECISION_0_get_mut()) >> (1)))
        {
            (unsafe { fixed::Round_Up(this) });
        }
        (unsafe { fixed::Round_Down(this) });
    }
pub unsafe fn Saturate_43(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            > ((capvalue)
                .wrapping_mul((*PRECISION_0_get_mut()))))
        {
            (*this).Data.Raw = (capvalue)
                .wrapping_mul((*PRECISION_0_get_mut()));
        }
    }
pub unsafe fn Saturate_44(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { ((*this)) > ((*(capvalue))) }) {
            (*this) = (*capvalue);
        }
    }
pub unsafe fn Sub_Saturate_45(this: *mut Self, mut capvalue: u32) {
        if (((*this).Data.Raw)
            >= ((capvalue)
                .wrapping_mul((*PRECISION_0_get_mut()))))
        {
            (*this).Data.Raw = ((capvalue)
                .wrapping_mul((*PRECISION_0_get_mut())))
            .wrapping_sub((1_u32 as u32));
        }
    }
pub unsafe fn Sub_Saturate_46(this: *mut Self, capvalue: *const fixed) {
        if (unsafe { ((*this)) >= ((*(capvalue))) }) {
            (*this).Data.Raw = ((*capvalue).Data.Raw).wrapping_sub((1_u32 as u32));
        }
    }
pub unsafe fn Inverse(this: *mut Self) {
        {
            let mut __tmp_24: fixed = std::mem::zeroed();
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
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
                (*this) = _arg0;
            })
        };
    }
pub unsafe fn To_ASCII(
        this: *const Self,
        mut buffer: *mut c_char,
        mut maxlen: i32,
    ) -> i32 {
        if (buffer).is_null() {
            return (0);
        }
        let mut whole: u32 = ((*this).Data.Composite.Whole as u32);
        let mut frac: u32 = (((*this).Data.Composite.Fraction as u32)
            .wrapping_mul((1000_u32 as u32)))
        .wrapping_div((*PRECISION_0_get_mut()));
        let mut tbuffer: [c_char; 32] = [(0 as c_char); 32];
        if ((frac) == (0_u32)) {
            (unsafe {
                cnc_sprintf(
                    tbuffer.as_mut_ptr(),
                    c"%u".as_ptr(),
                    Box::new([(whole).into()]),
                )
            });
        } else {
            (unsafe {
                cnc_sprintf(
                    tbuffer.as_mut_ptr(),
                    c"%u.%02u".as_ptr(),
                    Box::new([(whole).into(), (frac).into()]),
                )
            });
            let mut ptr: *mut c_char = (&mut tbuffer
                [((cnc_strlen((tbuffer.as_mut_ptr()).cast_const())).wrapping_sub(1_usize))]
                as *mut c_char);
            'loop_: while (((*ptr) as i32) == (('0' as c_char) as i32)) {
                (*ptr) = ('\0' as c_char);
                ptr.postfix_dec();
            }
        }
        if ((maxlen) == (-1_i32)) {
            maxlen = (((cnc_strlen((tbuffer.as_mut_ptr()).cast_const())).wrapping_add(1_usize))
                as i32);
        }
        (unsafe {
            cnc_strncpy(
                buffer,
                (tbuffer.as_mut_ptr()).cast_const(),
                (maxlen as usize),
            )
        });
        let mut len: i32 = ((cnc_strlen((tbuffer.as_mut_ptr()).cast_const())) as i32);
        if ((len) < ((maxlen) - (1))) {
            return (len);
        }
        return ((maxlen) - (1));
    }
pub unsafe fn As_ASCII(this: *const Self) -> *const c_char {
        (unsafe {
            let _buffer: *mut c_char =
                (*buffer_35_get_mut()).as_mut_ptr();
            let _maxlen: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
            fixed::To_ASCII(this, _buffer, _maxlen)
        });
        return ((*buffer_35_get_mut()).as_mut_ptr())
            .cast_const();
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _1_2_23_SyncCell<T>(T);
impl<T> std::ops::Deref for _1_2_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _1_2_23_SyncCell<T> {}
unsafe impl<T> Send for _1_2_23_SyncCell<T> {}

unsafe fn __static_init__1_2_23() -> _1_2_23_SyncCell<fixed> {
    _1_2_23_SyncCell(unsafe { 
    {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_5(&raw mut __v, 1, 2);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _1_2_23: std::sync::OnceLock<_1_2_23_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _1_2_23_get() -> &'static fixed {
    &_1_2_23.get_or_init(|| unsafe { __static_init__1_2_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _1_2_23_get_mut() -> &'static mut fixed {
    let cell = _1_2_23.get_or_init(|| unsafe { __static_init__1_2_23() });
    &mut (*(cell as *const _1_2_23_SyncCell<fixed> as *mut _1_2_23_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _1_3_24_SyncCell<T>(T);
impl<T> std::ops::Deref for _1_3_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _1_3_24_SyncCell<T> {}
unsafe impl<T> Send for _1_3_24_SyncCell<T> {}

unsafe fn __static_init__1_3_24() -> _1_3_24_SyncCell<fixed> {
    _1_3_24_SyncCell(unsafe { 
    {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_5(&raw mut __v, 1, 3);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _1_3_24: std::sync::OnceLock<_1_3_24_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _1_3_24_get() -> &'static fixed {
    &_1_3_24.get_or_init(|| unsafe { __static_init__1_3_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _1_3_24_get_mut() -> &'static mut fixed {
    let cell = _1_3_24.get_or_init(|| unsafe { __static_init__1_3_24() });
    &mut (*(cell as *const _1_3_24_SyncCell<fixed> as *mut _1_3_24_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _1_4_25_SyncCell<T>(T);
impl<T> std::ops::Deref for _1_4_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _1_4_25_SyncCell<T> {}
unsafe impl<T> Send for _1_4_25_SyncCell<T> {}

unsafe fn __static_init__1_4_25() -> _1_4_25_SyncCell<fixed> {
    _1_4_25_SyncCell(unsafe { 
    {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_5(&raw mut __v, 1, 4);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _1_4_25: std::sync::OnceLock<_1_4_25_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _1_4_25_get() -> &'static fixed {
    &_1_4_25.get_or_init(|| unsafe { __static_init__1_4_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _1_4_25_get_mut() -> &'static mut fixed {
    let cell = _1_4_25.get_or_init(|| unsafe { __static_init__1_4_25() });
    &mut (*(cell as *const _1_4_25_SyncCell<fixed> as *mut _1_4_25_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _3_4_26_SyncCell<T>(T);
impl<T> std::ops::Deref for _3_4_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _3_4_26_SyncCell<T> {}
unsafe impl<T> Send for _3_4_26_SyncCell<T> {}

unsafe fn __static_init__3_4_26() -> _3_4_26_SyncCell<fixed> {
    _3_4_26_SyncCell(unsafe { 
    {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_5(&raw mut __v, 3, 4);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _3_4_26: std::sync::OnceLock<_3_4_26_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _3_4_26_get() -> &'static fixed {
    &_3_4_26.get_or_init(|| unsafe { __static_init__3_4_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _3_4_26_get_mut() -> &'static mut fixed {
    let cell = _3_4_26.get_or_init(|| unsafe { __static_init__3_4_26() });
    &mut (*(cell as *const _3_4_26_SyncCell<fixed> as *mut _3_4_26_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _2_3_27_SyncCell<T>(T);
impl<T> std::ops::Deref for _2_3_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _2_3_27_SyncCell<T> {}
unsafe impl<T> Send for _2_3_27_SyncCell<T> {}

unsafe fn __static_init__2_3_27() -> _2_3_27_SyncCell<fixed> {
    _2_3_27_SyncCell(unsafe { 
    {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_5(&raw mut __v, 2, 3);
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static _2_3_27: std::sync::OnceLock<_2_3_27_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _2_3_27_get() -> &'static fixed {
    &_2_3_27.get_or_init(|| unsafe { __static_init__2_3_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _2_3_27_get_mut() -> &'static mut fixed {
    let cell = _2_3_27.get_or_init(|| unsafe { __static_init__2_3_27() });
    &mut (*(cell as *const _2_3_27_SyncCell<fixed> as *mut _2_3_27_SyncCell<fixed>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buffer_35_SyncCell<T>(T);
impl<T> std::ops::Deref for buffer_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buffer_35_SyncCell<T> {}
unsafe impl<T> Send for buffer_35_SyncCell<T> {}

unsafe fn __static_init_buffer_35() -> buffer_35_SyncCell<[c_char; 32]> {
    buffer_35_SyncCell(unsafe {  [(0 as c_char); 32] 
    })
}

/// The static, initialised exactly once.
pub static buffer_35: std::sync::OnceLock<buffer_35_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buffer_35_get() -> &'static [c_char; 32] {
    &buffer_35.get_or_init(|| unsafe { __static_init_buffer_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buffer_35_get_mut() -> &'static mut [c_char; 32] {
    let cell = buffer_35.get_or_init(|| unsafe { __static_init_buffer_35() });
    &mut (*(cell as *const buffer_35_SyncCell<[c_char; 32]> as *mut buffer_35_SyncCell<[c_char; 32]>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_0_get();
    *_1_2_23_get();
    *_1_3_24_get();
    *_1_4_25_get();
    *_3_4_26_get();
    *_2_3_27_get();
}
