use std::ffi::{c_char, c_void};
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
        (*this).Data.Raw >>= rvalue;
        return &mut (*this);
    }
pub unsafe fn operator_shl_assign(this: *mut Self, mut rvalue: u32) -> *mut fixed {
        (*this).Data.Raw <<= rvalue;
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
pub type UnitType = c_char;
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
pub type LandType = c_char;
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
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type ThemeType = c_char;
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
pub type MissionType = c_char;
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
pub type HousesType = c_char;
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
pub type AnimType = c_char;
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
#[derive(Default)]
pub struct GroundType {
    pub Cost: [fixed; 5],
    pub Build: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCINIClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WarheadTypeClass {}
impl WarheadTypeClass {
pub unsafe fn construct_1(this: *mut Self, mut n: *const c_char) {
        (*StubRecord_43_get_mut())
            .WarheadTypeClassNews
            .postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*StubRecord_43_get_mut())
            .WarheadTypeClassReadINI
            .postfix_inc();
    }
}
impl Default for WarheadTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WarheadTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WeaponTypeClass {}
impl WeaponTypeClass {
pub unsafe fn construct_1(this: *mut Self, mut n: *const c_char) {
        (*StubRecord_43_get_mut())
            .WeaponTypeClassNews
            .postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*StubRecord_43_get_mut())
            .WeaponTypeClassReadINI
            .postfix_inc();
    }
}
impl Default for WeaponTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WeaponTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletTypeClass {}
impl BulletTypeClass {
pub unsafe fn construct_1(this: *mut Self, mut n: *const c_char) {
        (*StubRecord_43_get_mut())
            .BulletTypeClassNews
            .postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*StubRecord_43_get_mut())
            .BulletTypeClassReadINI
            .postfix_inc();
    }
}
impl Default for BulletTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitTypeClass {}
impl UnitTypeClass {
pub unsafe fn construct_1(this: *mut Self, mut n: *const c_char) {
        (*StubRecord_43_get_mut())
            .UnitTypeClassNews
            .postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*StubRecord_43_get_mut())
            .UnitTypeClassReadINI
            .postfix_inc();
    }
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {}
impl InfantryTypeClass {
pub unsafe fn construct_1(this: *mut Self, mut n: *const c_char) {
        (*StubRecord_43_get_mut())
            .InfantryTypeClassNews
            .postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*StubRecord_43_get_mut())
            .InfantryTypeClassReadINI
            .postfix_inc();
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VesselTypeClass {}
impl VesselTypeClass {
pub unsafe fn construct_1(this: *mut Self, mut n: *const c_char) {
        (*StubRecord_43_get_mut())
            .VesselTypeClassNews
            .postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*StubRecord_43_get_mut())
            .VesselTypeClassReadINI
            .postfix_inc();
    }
}
impl Default for VesselTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftTypeClass {}
impl AircraftTypeClass {
pub unsafe fn construct_1(this: *mut Self, mut n: *const c_char) {
        (*StubRecord_43_get_mut())
            .AircraftTypeClassNews
            .postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*StubRecord_43_get_mut())
            .AircraftTypeClassReadINI
            .postfix_inc();
    }
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {}
impl BuildingTypeClass {
pub unsafe fn construct_1(this: *mut Self, mut n: *const c_char) {
        (*StubRecord_43_get_mut())
            .BuildingTypeClassNews
            .postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*StubRecord_43_get_mut())
            .BuildingTypeClassReadINI
            .postfix_inc();
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Warheads_Heap {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Weapons_Heap {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypes_Heap {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypes_Heap {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryTypes_Heap {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselTypes_Heap {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypes_Heap {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypes_Heap {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MissionControlClass {
    pub Mission: MissionType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ChronalVortexClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub UseMCVDeploy: bool,
    pub IsMCVDeploy: bool,
}
#[repr(C)]
#[derive(Default)]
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
    /// Packed bitfields: IsBuildSlowdown bits 0..1, IsWallDestroyer bits 1..2, IsContentScan bits 2..3.
    pub Bits: u32,
}
impl DifficultyClass {
    #[inline]
    pub fn get_IsBuildSlowdown(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuildSlowdown(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsWallDestroyer(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsWallDestroyer(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsContentScan(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsContentScan(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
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
#[derive(Copy, Clone)]
pub struct StubINIEntry {
    pub Section: [c_char; 64],
    pub Entry: [c_char; 64],
    pub Value: [c_char; 128],
}
impl Default for StubINIEntry {
    fn default() -> Self {
        unsafe {
            StubINIEntry {
                Section: [(0 as c_char); 64],
                Entry: [(0 as c_char); 64],
                Value: [(0 as c_char); 128],
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubINI_62_SyncCell<T>(T);
impl<T> std::ops::Deref for StubINI_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubINI_62_SyncCell<T> {}
unsafe impl<T> Send for StubINI_62_SyncCell<T> {}

unsafe fn __static_init_StubINI_62() -> StubINI_62_SyncCell<[StubINIEntry; 512]> {
    StubINI_62_SyncCell(unsafe {  [<StubINIEntry>::default(); 512]
    })
}

/// The static, initialised exactly once.
pub static StubINI_62: std::sync::OnceLock<StubINI_62_SyncCell<[StubINIEntry; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubINI_62_get() -> &'static [StubINIEntry; 512] {
    &StubINI_62.get_or_init(|| unsafe { __static_init_StubINI_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubINI_62_get_mut() -> &'static mut [StubINIEntry; 512] {
    let cell = StubINI_62.get_or_init(|| unsafe { __static_init_StubINI_62() });
    &mut (*(cell as *const StubINI_62_SyncCell<[StubINIEntry; 512]> as *mut StubINI_62_SyncCell<[StubINIEntry; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubINICount_63_SyncCell<T>(T);
impl<T> std::ops::Deref for StubINICount_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubINICount_63_SyncCell<T> {}
unsafe impl<T> Send for StubINICount_63_SyncCell<T> {}

unsafe fn __static_init_StubINICount_63() -> StubINICount_63_SyncCell<i32> {
    StubINICount_63_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubINICount_63: std::sync::OnceLock<StubINICount_63_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubINICount_63_get() -> &'static i32 {
    &StubINICount_63.get_or_init(|| unsafe { __static_init_StubINICount_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubINICount_63_get_mut() -> &'static mut i32 {
    let cell = StubINICount_63.get_or_init(|| unsafe { __static_init_StubINICount_63() });
    &mut (*(cell as *const StubINICount_63_SyncCell<i32> as *mut StubINICount_63_SyncCell<i32>)).0
}
pub unsafe fn Stub_INI_Clear_64() {
    (*StubINICount_63_get_mut()) = 0;
    {
        let mut byte_0 = ((*StubINI_62_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[StubINIEntry; 512]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*StubINI_62_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
}
pub unsafe fn Stub_INI_Set_65(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut value: *const c_char,
) {
    if ((*StubINICount_63_get_mut()) >= (512)) {
        return;
    }
    let e: *mut StubINIEntry = &mut (*StubINI_62_get_mut())
        [((*StubINICount_63_get_mut()).postfix_inc())
            as usize];
    (unsafe {
        cnc_snprintf(
            (*e).Section.as_mut_ptr() as *mut c_char,
            ::std::mem::size_of::<[c_char; 64]>() as usize,
            c"%s".as_ptr() as *const c_char,
            (if !(section).is_null() {
                section
            } else {
                c"".as_ptr()
            }),
        )
    });
    (unsafe {
        cnc_snprintf(
            (*e).Entry.as_mut_ptr() as *mut c_char,
            ::std::mem::size_of::<[c_char; 64]>() as usize,
            c"%s".as_ptr() as *const c_char,
            (if !(entry).is_null() {
                entry
            } else {
                c"".as_ptr()
            }),
        )
    });
    (unsafe {
        cnc_snprintf(
            (*e).Value.as_mut_ptr() as *mut c_char,
            ::std::mem::size_of::<[c_char; 128]>() as usize,
            c"%s".as_ptr() as *const c_char,
            (if !(value).is_null() {
                value
            } else {
                c"".as_ptr()
            }),
        )
    });
}
pub unsafe fn Stub_INI_Find_66(
    mut section: *const c_char,
    mut entry: *const c_char,
) -> *mut StubINIEntry {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*StubINICount_63_get_mut())) {
            'for_body: {
                if ((cnc_strcasecmp(
                    ((*StubINI_62_get_mut())[(i) as usize]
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
                    || ((cnc_strcasecmp(
                        ((*StubINI_62_get_mut())
                            [(i) as usize]
                            .Entry
                            .as_mut_ptr())
                        .cast_const(),
                        entry,
                    )) == (0))
                {
                    return (&mut (*StubINI_62_get_mut())
                        [(i) as usize] as *mut StubINIEntry);
                }
            }
            i.postfix_inc();
        }
    }
    return std::ptr::null_mut();
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubRecord_43_SyncCell<T>(T);
impl<T> std::ops::Deref for StubRecord_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubRecord_43_SyncCell<T> {}
unsafe impl<T> Send for StubRecord_43_SyncCell<T> {}

unsafe fn __static_init_StubRecord_43() -> StubRecord_43_SyncCell<RulesStubRecord> {
    StubRecord_43_SyncCell(unsafe {  <RulesStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static StubRecord_43: std::sync::OnceLock<StubRecord_43_SyncCell<RulesStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubRecord_43_get() -> &'static RulesStubRecord {
    &StubRecord_43.get_or_init(|| unsafe { __static_init_StubRecord_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubRecord_43_get_mut() -> &'static mut RulesStubRecord {
    let cell = StubRecord_43.get_or_init(|| unsafe { __static_init_StubRecord_43() });
    &mut (*(cell as *const StubRecord_43_SyncCell<RulesStubRecord> as *mut StubRecord_43_SyncCell<RulesStubRecord>)).0
}
impl CCINIClass {
pub unsafe fn Is_Present_1(this: *const Self, mut section: *const c_char) -> bool {
        return !((unsafe { Stub_INI_Find_66(section, std::ptr::null()) }).is_null());
    }
pub unsafe fn Is_Present_2(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> bool {
        return !((unsafe { Stub_INI_Find_66(section, entry) }).is_null());
    }
pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: i32,
    ) -> i32 {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        return if !(e).is_null() {
            (unsafe { cnc_atoi(((*e).Value.as_mut_ptr()).cast_const()) })
        } else {
            defvalue
        };
    }
pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: bool,
    ) -> bool {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        if (e).is_null() {
            return defvalue;
        }
        let mut c: c_char = (*e).Value[(0) as usize];
        if ((((c as i32) == (('y' as c_char) as i32))
            || ((c as i32) == (('Y' as c_char) as i32)))
            || ((c as i32) == (('t' as c_char) as i32)))
            || ((c as i32) == (('T' as c_char) as i32))
        {
            return true;
        }
        if ((((c as i32) == (('n' as c_char) as i32))
            || ((c as i32) == (('N' as c_char) as i32)))
            || ((c as i32) == (('f' as c_char) as i32)))
            || ((c as i32) == (('F' as c_char) as i32))
        {
            return false;
        }
        return ((unsafe { cnc_atoi(((*e).Value.as_mut_ptr()).cast_const()) }) != (0));
    }
pub unsafe fn Get_Fixed_5(
        this: *const Self,
        __return: *mut fixed,
        mut section: *const c_char,
        mut entry: *const c_char,
        defvalue: *mut fixed,
    ) {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        __return.write(if !(e).is_null() {
            {
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_4(&raw mut __v, ((*e).Value.as_mut_ptr()).cast_const());
                __v
            }
        } else {
            {
                let mut __v: fixed = std::mem::zeroed();
                std::ptr::copy(defvalue, &raw mut __v, 1);;
                __v
            }
        });
        return;
    }
pub unsafe fn Get_Fixed_6(
        this: *const Self,
        __return: *mut fixed,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: i32,
    ) {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        __return.write(if !(e).is_null() {
            {
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_4(&raw mut __v, ((*e).Value.as_mut_ptr()).cast_const());
                __v
            }
        } else {
            {
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_1(&raw mut __v, defvalue);
                __v
            }
        });
        return;
    }
pub unsafe fn Get_Fixed_7(
        this: *const Self,
        __return: *mut fixed,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: *const c_char,
    ) {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        __return.write(if !(e).is_null() {
            {
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_4(&raw mut __v, ((*e).Value.as_mut_ptr()).cast_const());
                __v
            }
        } else {
            {
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_4(&raw mut __v, defvalue);
                __v
            }
        });
        return;
    }
pub unsafe fn Get_Lepton(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: u16,
    ) -> u16 {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        return if !(e).is_null() {
            ((unsafe { cnc_atoi(((*e).Value.as_mut_ptr()).cast_const()) }) as u16)
        } else {
            defvalue
        };
    }
pub unsafe fn Get_MPHType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: MPHType,
    ) -> MPHType {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        return if !(e).is_null() {
            ((unsafe { cnc_atoi(((*e).Value.as_mut_ptr()).cast_const()) }) as MPHType)
        } else {
            defvalue
        };
    }
pub unsafe fn Get_UnitType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: UnitType,
    ) -> UnitType {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        if (e).is_null() {
            return defvalue;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (((::std::mem::size_of::<[*const c_char; 14]>() as usize)
                    .wrapping_div((::std::mem::size_of::<*const c_char>() as usize)))
                    as i32))
            {
                'for_body: {
                    if ((cnc_strcasecmp(
                        ((*e).Value.as_mut_ptr()).cast_const(),
                        (*names_67_get_mut())[(i) as usize],
                    )) == (0))
                    {
                        return ((i) as UnitType);
                    }
                }
                i.postfix_inc();
            }
        }
        if ((cnc_strcasecmp(
            ((*e).Value.as_mut_ptr()).cast_const(),
            c"UNIT_NONE".as_ptr(),
        )) == (0))
        {
            return UnitType_UNIT_NONE;
        }
        return defvalue;
    }
pub unsafe fn Get_CrateType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: CrateType,
    ) -> CrateType {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        if (e).is_null() {
            return defvalue;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (((::std::mem::size_of::<[*const c_char; 18]>() as usize)
                    .wrapping_div((::std::mem::size_of::<*const c_char>() as usize)))
                    as i32))
            {
                'for_body: {
                    if ((cnc_strcasecmp(
                        ((*e).Value.as_mut_ptr()).cast_const(),
                        (*names_68_get_mut())[(i) as usize],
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
pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: *const c_char,
        mut buffer: *mut c_char,
        mut size: i32,
    ) -> i32 {
        let mut e: *mut StubINIEntry = (unsafe { Stub_INI_Find_66(section, entry) });
        let mut value: *const c_char = if !(e).is_null() {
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
                cnc_snprintf(
                    buffer as *mut c_char,
                    (size as usize) as usize,
                    c"%s".as_ptr() as *const c_char,
                    (value),
                )
            });
        }
        return ((!((e).is_null())) as i32);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct names_67_SyncCell<T>(T);
impl<T> std::ops::Deref for names_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for names_67_SyncCell<T> {}
unsafe impl<T> Send for names_67_SyncCell<T> {}

unsafe fn __static_init_names_67() -> names_67_SyncCell<[*const c_char; 14]> {
    names_67_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static names_67: std::sync::OnceLock<names_67_SyncCell<[*const c_char; 14]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn names_67_get() -> &'static [*const c_char; 14] {
    &names_67.get_or_init(|| unsafe { __static_init_names_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn names_67_get_mut() -> &'static mut [*const c_char; 14] {
    let cell = names_67.get_or_init(|| unsafe { __static_init_names_67() });
    &mut (*(cell as *const names_67_SyncCell<[*const c_char; 14]> as *mut names_67_SyncCell<[*const c_char; 14]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct names_68_SyncCell<T>(T);
impl<T> std::ops::Deref for names_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for names_68_SyncCell<T> {}
unsafe impl<T> Send for names_68_SyncCell<T> {}

unsafe fn __static_init_names_68() -> names_68_SyncCell<[*const c_char; 18]> {
    names_68_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static names_68: std::sync::OnceLock<names_68_SyncCell<[*const c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn names_68_get() -> &'static [*const c_char; 18] {
    &names_68.get_or_init(|| unsafe { __static_init_names_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn names_68_get_mut() -> &'static mut [*const c_char; 18] {
    let cell = names_68.get_or_init(|| unsafe { __static_init_names_68() });
    &mut (*(cell as *const names_68_SyncCell<[*const c_char; 18]> as *mut names_68_SyncCell<[*const c_char; 18]>)).0
}

impl Warheads_Heap {
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*StubRecord_43_get_mut())
            .WarheadTypeClassNews;
    }
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut WarheadTypeClass {
        return (&raw mut (*dummy_69_get_mut())
            as *mut WarheadTypeClass);
    }
pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_69_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_69_SyncCell<T> {}
unsafe impl<T> Send for dummy_69_SyncCell<T> {}

unsafe fn __static_init_dummy_69() -> dummy_69_SyncCell<WarheadTypeClass> {
    dummy_69_SyncCell(unsafe {
    {
        let mut __v: WarheadTypeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static dummy_69: std::sync::OnceLock<dummy_69_SyncCell<WarheadTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_69_get() -> &'static WarheadTypeClass {
    &dummy_69.get_or_init(|| unsafe { __static_init_dummy_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_69_get_mut() -> &'static mut WarheadTypeClass {
    let cell = dummy_69.get_or_init(|| unsafe { __static_init_dummy_69() });
    &mut (*(cell as *const dummy_69_SyncCell<WarheadTypeClass> as *mut dummy_69_SyncCell<WarheadTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Warheads_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Warheads_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Warheads_44_SyncCell<T> {}
unsafe impl<T> Send for Warheads_44_SyncCell<T> {}

unsafe fn __static_init_Warheads_44() -> Warheads_44_SyncCell<Warheads_Heap> {
    Warheads_44_SyncCell(unsafe {  <Warheads_Heap>::default()
    })
}

/// The static, initialised exactly once.
pub static Warheads_44: std::sync::OnceLock<Warheads_44_SyncCell<Warheads_Heap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Warheads_44_get() -> &'static Warheads_Heap {
    &Warheads_44.get_or_init(|| unsafe { __static_init_Warheads_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Warheads_44_get_mut() -> &'static mut Warheads_Heap {
    let cell = Warheads_44.get_or_init(|| unsafe { __static_init_Warheads_44() });
    &mut (*(cell as *const Warheads_44_SyncCell<Warheads_Heap> as *mut Warheads_44_SyncCell<Warheads_Heap>)).0
}
impl Weapons_Heap {
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*StubRecord_43_get_mut()).WeaponTypeClassNews;
    }
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut WeaponTypeClass {
        return (&raw mut (*dummy_70_get_mut())
            as *mut WeaponTypeClass);
    }
pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_70_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_70_SyncCell<T> {}
unsafe impl<T> Send for dummy_70_SyncCell<T> {}

unsafe fn __static_init_dummy_70() -> dummy_70_SyncCell<WeaponTypeClass> {
    dummy_70_SyncCell(unsafe {
    {
        let mut __v: WeaponTypeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static dummy_70: std::sync::OnceLock<dummy_70_SyncCell<WeaponTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_70_get() -> &'static WeaponTypeClass {
    &dummy_70.get_or_init(|| unsafe { __static_init_dummy_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_70_get_mut() -> &'static mut WeaponTypeClass {
    let cell = dummy_70.get_or_init(|| unsafe { __static_init_dummy_70() });
    &mut (*(cell as *const dummy_70_SyncCell<WeaponTypeClass> as *mut dummy_70_SyncCell<WeaponTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Weapons_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Weapons_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Weapons_45_SyncCell<T> {}
unsafe impl<T> Send for Weapons_45_SyncCell<T> {}

unsafe fn __static_init_Weapons_45() -> Weapons_45_SyncCell<Weapons_Heap> {
    Weapons_45_SyncCell(unsafe {  <Weapons_Heap>::default()
    })
}

/// The static, initialised exactly once.
pub static Weapons_45: std::sync::OnceLock<Weapons_45_SyncCell<Weapons_Heap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Weapons_45_get() -> &'static Weapons_Heap {
    &Weapons_45.get_or_init(|| unsafe { __static_init_Weapons_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Weapons_45_get_mut() -> &'static mut Weapons_Heap {
    let cell = Weapons_45.get_or_init(|| unsafe { __static_init_Weapons_45() });
    &mut (*(cell as *const Weapons_45_SyncCell<Weapons_Heap> as *mut Weapons_45_SyncCell<Weapons_Heap>)).0
}
impl BulletTypes_Heap {
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*StubRecord_43_get_mut()).BulletTypeClassNews;
    }
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BulletTypeClass {
        return (&raw mut (*dummy_71_get_mut())
            as *mut BulletTypeClass);
    }
pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_71_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_71_SyncCell<T> {}
unsafe impl<T> Send for dummy_71_SyncCell<T> {}

unsafe fn __static_init_dummy_71() -> dummy_71_SyncCell<BulletTypeClass> {
    dummy_71_SyncCell(unsafe {
    {
        let mut __v: BulletTypeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static dummy_71: std::sync::OnceLock<dummy_71_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_71_get() -> &'static BulletTypeClass {
    &dummy_71.get_or_init(|| unsafe { __static_init_dummy_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_71_get_mut() -> &'static mut BulletTypeClass {
    let cell = dummy_71.get_or_init(|| unsafe { __static_init_dummy_71() });
    &mut (*(cell as *const dummy_71_SyncCell<BulletTypeClass> as *mut dummy_71_SyncCell<BulletTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BulletTypes_46_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletTypes_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletTypes_46_SyncCell<T> {}
unsafe impl<T> Send for BulletTypes_46_SyncCell<T> {}

unsafe fn __static_init_BulletTypes_46() -> BulletTypes_46_SyncCell<BulletTypes_Heap> {
    BulletTypes_46_SyncCell(unsafe {  <BulletTypes_Heap>::default()
    })
}

/// The static, initialised exactly once.
pub static BulletTypes_46: std::sync::OnceLock<BulletTypes_46_SyncCell<BulletTypes_Heap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletTypes_46_get() -> &'static BulletTypes_Heap {
    &BulletTypes_46.get_or_init(|| unsafe { __static_init_BulletTypes_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletTypes_46_get_mut() -> &'static mut BulletTypes_Heap {
    let cell = BulletTypes_46.get_or_init(|| unsafe { __static_init_BulletTypes_46() });
    &mut (*(cell as *const BulletTypes_46_SyncCell<BulletTypes_Heap> as *mut BulletTypes_46_SyncCell<BulletTypes_Heap>)).0
}
impl UnitTypes_Heap {
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*StubRecord_43_get_mut()).UnitTypeClassNews;
    }
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut UnitTypeClass {
        return (&raw mut (*dummy_72_get_mut())
            as *mut UnitTypeClass);
    }
pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_72_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_72_SyncCell<T> {}
unsafe impl<T> Send for dummy_72_SyncCell<T> {}

unsafe fn __static_init_dummy_72() -> dummy_72_SyncCell<UnitTypeClass> {
    dummy_72_SyncCell(unsafe {
    {
        let mut __v: UnitTypeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static dummy_72: std::sync::OnceLock<dummy_72_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_72_get() -> &'static UnitTypeClass {
    &dummy_72.get_or_init(|| unsafe { __static_init_dummy_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_72_get_mut() -> &'static mut UnitTypeClass {
    let cell = dummy_72.get_or_init(|| unsafe { __static_init_dummy_72() });
    &mut (*(cell as *const dummy_72_SyncCell<UnitTypeClass> as *mut dummy_72_SyncCell<UnitTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitTypes_47_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitTypes_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitTypes_47_SyncCell<T> {}
unsafe impl<T> Send for UnitTypes_47_SyncCell<T> {}

unsafe fn __static_init_UnitTypes_47() -> UnitTypes_47_SyncCell<UnitTypes_Heap> {
    UnitTypes_47_SyncCell(unsafe {  <UnitTypes_Heap>::default()
    })
}

/// The static, initialised exactly once.
pub static UnitTypes_47: std::sync::OnceLock<UnitTypes_47_SyncCell<UnitTypes_Heap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitTypes_47_get() -> &'static UnitTypes_Heap {
    &UnitTypes_47.get_or_init(|| unsafe { __static_init_UnitTypes_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitTypes_47_get_mut() -> &'static mut UnitTypes_Heap {
    let cell = UnitTypes_47.get_or_init(|| unsafe { __static_init_UnitTypes_47() });
    &mut (*(cell as *const UnitTypes_47_SyncCell<UnitTypes_Heap> as *mut UnitTypes_47_SyncCell<UnitTypes_Heap>)).0
}
impl InfantryTypes_Heap {
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*StubRecord_43_get_mut())
            .InfantryTypeClassNews;
    }
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryTypeClass {
        return (&raw mut (*dummy_73_get_mut())
            as *mut InfantryTypeClass);
    }
pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_73_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_73_SyncCell<T> {}
unsafe impl<T> Send for dummy_73_SyncCell<T> {}

unsafe fn __static_init_dummy_73() -> dummy_73_SyncCell<InfantryTypeClass> {
    dummy_73_SyncCell(unsafe {
    {
        let mut __v: InfantryTypeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static dummy_73: std::sync::OnceLock<dummy_73_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_73_get() -> &'static InfantryTypeClass {
    &dummy_73.get_or_init(|| unsafe { __static_init_dummy_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_73_get_mut() -> &'static mut InfantryTypeClass {
    let cell = dummy_73.get_or_init(|| unsafe { __static_init_dummy_73() });
    &mut (*(cell as *const dummy_73_SyncCell<InfantryTypeClass> as *mut dummy_73_SyncCell<InfantryTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InfantryTypes_48_SyncCell<T>(T);
impl<T> std::ops::Deref for InfantryTypes_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InfantryTypes_48_SyncCell<T> {}
unsafe impl<T> Send for InfantryTypes_48_SyncCell<T> {}

unsafe fn __static_init_InfantryTypes_48() -> InfantryTypes_48_SyncCell<InfantryTypes_Heap> {
    InfantryTypes_48_SyncCell(unsafe {  <InfantryTypes_Heap>::default()
    })
}

/// The static, initialised exactly once.
pub static InfantryTypes_48: std::sync::OnceLock<InfantryTypes_48_SyncCell<InfantryTypes_Heap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_48_get() -> &'static InfantryTypes_Heap {
    &InfantryTypes_48.get_or_init(|| unsafe { __static_init_InfantryTypes_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_48_get_mut() -> &'static mut InfantryTypes_Heap {
    let cell = InfantryTypes_48.get_or_init(|| unsafe { __static_init_InfantryTypes_48() });
    &mut (*(cell as *const InfantryTypes_48_SyncCell<InfantryTypes_Heap> as *mut InfantryTypes_48_SyncCell<InfantryTypes_Heap>)).0
}
impl VesselTypes_Heap {
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*StubRecord_43_get_mut()).VesselTypeClassNews;
    }
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut VesselTypeClass {
        return (&raw mut (*dummy_74_get_mut())
            as *mut VesselTypeClass);
    }
pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_74_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_74_SyncCell<T> {}
unsafe impl<T> Send for dummy_74_SyncCell<T> {}

unsafe fn __static_init_dummy_74() -> dummy_74_SyncCell<VesselTypeClass> {
    dummy_74_SyncCell(unsafe {
    {
        let mut __v: VesselTypeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static dummy_74: std::sync::OnceLock<dummy_74_SyncCell<VesselTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_74_get() -> &'static VesselTypeClass {
    &dummy_74.get_or_init(|| unsafe { __static_init_dummy_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_74_get_mut() -> &'static mut VesselTypeClass {
    let cell = dummy_74.get_or_init(|| unsafe { __static_init_dummy_74() });
    &mut (*(cell as *const dummy_74_SyncCell<VesselTypeClass> as *mut dummy_74_SyncCell<VesselTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VesselTypes_49_SyncCell<T>(T);
impl<T> std::ops::Deref for VesselTypes_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VesselTypes_49_SyncCell<T> {}
unsafe impl<T> Send for VesselTypes_49_SyncCell<T> {}

unsafe fn __static_init_VesselTypes_49() -> VesselTypes_49_SyncCell<VesselTypes_Heap> {
    VesselTypes_49_SyncCell(unsafe {  <VesselTypes_Heap>::default()
    })
}

/// The static, initialised exactly once.
pub static VesselTypes_49: std::sync::OnceLock<VesselTypes_49_SyncCell<VesselTypes_Heap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VesselTypes_49_get() -> &'static VesselTypes_Heap {
    &VesselTypes_49.get_or_init(|| unsafe { __static_init_VesselTypes_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VesselTypes_49_get_mut() -> &'static mut VesselTypes_Heap {
    let cell = VesselTypes_49.get_or_init(|| unsafe { __static_init_VesselTypes_49() });
    &mut (*(cell as *const VesselTypes_49_SyncCell<VesselTypes_Heap> as *mut VesselTypes_49_SyncCell<VesselTypes_Heap>)).0
}
impl AircraftTypes_Heap {
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*StubRecord_43_get_mut())
            .AircraftTypeClassNews;
    }
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AircraftTypeClass {
        return (&raw mut (*dummy_75_get_mut())
            as *mut AircraftTypeClass);
    }
pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_75_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_75_SyncCell<T> {}
unsafe impl<T> Send for dummy_75_SyncCell<T> {}

unsafe fn __static_init_dummy_75() -> dummy_75_SyncCell<AircraftTypeClass> {
    dummy_75_SyncCell(unsafe {
    {
        let mut __v: AircraftTypeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static dummy_75: std::sync::OnceLock<dummy_75_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_75_get() -> &'static AircraftTypeClass {
    &dummy_75.get_or_init(|| unsafe { __static_init_dummy_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_75_get_mut() -> &'static mut AircraftTypeClass {
    let cell = dummy_75.get_or_init(|| unsafe { __static_init_dummy_75() });
    &mut (*(cell as *const dummy_75_SyncCell<AircraftTypeClass> as *mut dummy_75_SyncCell<AircraftTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AircraftTypes_50_SyncCell<T>(T);
impl<T> std::ops::Deref for AircraftTypes_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AircraftTypes_50_SyncCell<T> {}
unsafe impl<T> Send for AircraftTypes_50_SyncCell<T> {}

unsafe fn __static_init_AircraftTypes_50() -> AircraftTypes_50_SyncCell<AircraftTypes_Heap> {
    AircraftTypes_50_SyncCell(unsafe {  <AircraftTypes_Heap>::default()
    })
}

/// The static, initialised exactly once.
pub static AircraftTypes_50: std::sync::OnceLock<AircraftTypes_50_SyncCell<AircraftTypes_Heap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypes_50_get() -> &'static AircraftTypes_Heap {
    &AircraftTypes_50.get_or_init(|| unsafe { __static_init_AircraftTypes_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypes_50_get_mut() -> &'static mut AircraftTypes_Heap {
    let cell = AircraftTypes_50.get_or_init(|| unsafe { __static_init_AircraftTypes_50() });
    &mut (*(cell as *const AircraftTypes_50_SyncCell<AircraftTypes_Heap> as *mut AircraftTypes_50_SyncCell<AircraftTypes_Heap>)).0
}
impl BuildingTypes_Heap {
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*StubRecord_43_get_mut())
            .BuildingTypeClassNews;
    }
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingTypeClass {
        return (&raw mut (*dummy_76_get_mut())
            as *mut BuildingTypeClass);
    }
pub unsafe fn Set_Heap(this: *mut Self, mut count: i32) {}
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_76_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_76_SyncCell<T> {}
unsafe impl<T> Send for dummy_76_SyncCell<T> {}

unsafe fn __static_init_dummy_76() -> dummy_76_SyncCell<BuildingTypeClass> {
    dummy_76_SyncCell(unsafe {
    {
        let mut __v: BuildingTypeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static dummy_76: std::sync::OnceLock<dummy_76_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_76_get() -> &'static BuildingTypeClass {
    &dummy_76.get_or_init(|| unsafe { __static_init_dummy_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_76_get_mut() -> &'static mut BuildingTypeClass {
    let cell = dummy_76.get_or_init(|| unsafe { __static_init_dummy_76() });
    &mut (*(cell as *const dummy_76_SyncCell<BuildingTypeClass> as *mut dummy_76_SyncCell<BuildingTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildingTypes_51_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildingTypes_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildingTypes_51_SyncCell<T> {}
unsafe impl<T> Send for BuildingTypes_51_SyncCell<T> {}

unsafe fn __static_init_BuildingTypes_51() -> BuildingTypes_51_SyncCell<BuildingTypes_Heap> {
    BuildingTypes_51_SyncCell(unsafe {  <BuildingTypes_Heap>::default()
    })
}

/// The static, initialised exactly once.
pub static BuildingTypes_51: std::sync::OnceLock<BuildingTypes_51_SyncCell<BuildingTypes_Heap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypes_51_get() -> &'static BuildingTypes_Heap {
    &BuildingTypes_51.get_or_init(|| unsafe { __static_init_BuildingTypes_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypes_51_get_mut() -> &'static mut BuildingTypes_Heap {
    let cell = BuildingTypes_51.get_or_init(|| unsafe { __static_init_BuildingTypes_51() });
    &mut (*(cell as *const BuildingTypes_51_SyncCell<BuildingTypes_Heap> as *mut BuildingTypes_51_SyncCell<BuildingTypes_Heap>)).0
}
impl HouseTypeClass {
pub unsafe fn As_Reference(mut house: HousesType) -> *mut HouseTypeClass {
        return &mut (*dummy_77_get_mut());
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*StubRecord_43_get_mut())
            .HouseReadINI
            .postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_77_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_77_SyncCell<T> {}
unsafe impl<T> Send for dummy_77_SyncCell<T> {}

unsafe fn __static_init_dummy_77() -> dummy_77_SyncCell<HouseTypeClass> {
    dummy_77_SyncCell(unsafe {
    {
        let mut __v: HouseTypeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static dummy_77: std::sync::OnceLock<dummy_77_SyncCell<HouseTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_77_get() -> &'static HouseTypeClass {
    &dummy_77.get_or_init(|| unsafe { __static_init_dummy_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_77_get_mut() -> &'static mut HouseTypeClass {
    let cell = dummy_77.get_or_init(|| unsafe { __static_init_dummy_77() });
    &mut (*(cell as *const dummy_77_SyncCell<HouseTypeClass> as *mut dummy_77_SyncCell<HouseTypeClass>)).0
}

impl MissionControlClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*StubRecord_43_get_mut())
            .MissionReadINI
            .postfix_inc();
    }
}
impl ThemeClass {
pub unsafe fn Base_Name(this: *const Self, mut theme: ThemeType) -> *const c_char {
        let mut index: i32 = (theme as i32);
        if ((index) < (0)) || ((index) >= (ThemeType_THEME_COUNT as i32)) {
            return c"".as_ptr();
        }
        return (*names_78_get_mut())[(index) as usize];
    }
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
        (*StubRecord_43_get_mut())
            .ThemeSets
            .postfix_inc();
        (*StubRecord_43_get_mut()).ThemeScenario
            [(index) as usize] = scenario;
        (*StubRecord_43_get_mut()).ThemeOwners
            [(index) as usize] = owners;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct names_78_SyncCell<T>(T);
impl<T> std::ops::Deref for names_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for names_78_SyncCell<T> {}
unsafe impl<T> Send for names_78_SyncCell<T> {}

unsafe fn __static_init_names_78() -> names_78_SyncCell<[*const c_char; 31]> {
    names_78_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static names_78: std::sync::OnceLock<names_78_SyncCell<[*const c_char; 31]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn names_78_get() -> &'static [*const c_char; 31] {
    &names_78.get_or_init(|| unsafe { __static_init_names_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn names_78_get_mut() -> &'static mut [*const c_char; 31] {
    let cell = names_78.get_or_init(|| unsafe { __static_init_names_78() });
    &mut (*(cell as *const names_78_SyncCell<[*const c_char; 31]> as *mut names_78_SyncCell<[*const c_char; 31]>)).0
}

impl ChronalVortexClass {
pub unsafe fn Set_Range(this: *mut Self, mut range: i32) {
        (*StubRecord_43_get_mut()).VortexRange = range;
    }
pub unsafe fn Set_Speed(this: *mut Self, mut speed: MPHType) {
        (*StubRecord_43_get_mut()).VortexSpeed =
            (speed as i32);
    }
pub unsafe fn Set_Damage(this: *mut Self, mut damage: i32) {
        (*StubRecord_43_get_mut()).VortexDamage = damage;
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ground_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Ground_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ground_53_SyncCell<T> {}
unsafe impl<T> Send for Ground_53_SyncCell<T> {}

unsafe fn __static_init_Ground_53() -> Ground_53_SyncCell<[GroundType; 9]> {
    Ground_53_SyncCell(unsafe {
        std::array::from_fn::<_, 9, _>(|_| {
            let mut __v: GroundType = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static Ground_53: std::sync::OnceLock<Ground_53_SyncCell<[GroundType; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ground_53_get() -> &'static [GroundType; 9] {
    &Ground_53.get_or_init(|| unsafe { __static_init_Ground_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ground_53_get_mut() -> &'static mut [GroundType; 9] {
    let cell = Ground_53.get_or_init(|| unsafe { __static_init_Ground_53() });
    &mut (*(cell as *const Ground_53_SyncCell<[GroundType; 9]> as *mut Ground_53_SyncCell<[GroundType; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MissionControl_54_SyncCell<T>(T);
impl<T> std::ops::Deref for MissionControl_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MissionControl_54_SyncCell<T> {}
unsafe impl<T> Send for MissionControl_54_SyncCell<T> {}

unsafe fn __static_init_MissionControl_54() -> MissionControl_54_SyncCell<[MissionControlClass; 23]> {
    MissionControl_54_SyncCell(unsafe {  [<MissionControlClass>::default(); 23]
    })
}

/// The static, initialised exactly once.
pub static MissionControl_54: std::sync::OnceLock<MissionControl_54_SyncCell<[MissionControlClass; 23]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MissionControl_54_get() -> &'static [MissionControlClass; 23] {
    &MissionControl_54.get_or_init(|| unsafe { __static_init_MissionControl_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MissionControl_54_get_mut() -> &'static mut [MissionControlClass; 23] {
    let cell = MissionControl_54.get_or_init(|| unsafe { __static_init_MissionControl_54() });
    &mut (*(cell as *const MissionControl_54_SyncCell<[MissionControlClass; 23]> as *mut MissionControl_54_SyncCell<[MissionControlClass; 23]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_55_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_55_SyncCell<T> {}
unsafe impl<T> Send for Theme_55_SyncCell<T> {}

unsafe fn __static_init_Theme_55() -> Theme_55_SyncCell<ThemeClass> {
    Theme_55_SyncCell(unsafe {  <ThemeClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Theme_55: std::sync::OnceLock<Theme_55_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_55_get() -> &'static ThemeClass {
    &Theme_55.get_or_init(|| unsafe { __static_init_Theme_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_55_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_55.get_or_init(|| unsafe { __static_init_Theme_55() });
    &mut (*(cell as *const Theme_55_SyncCell<ThemeClass> as *mut Theme_55_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChronalVortex_56_SyncCell<T>(T);
impl<T> std::ops::Deref for ChronalVortex_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChronalVortex_56_SyncCell<T> {}
unsafe impl<T> Send for ChronalVortex_56_SyncCell<T> {}

unsafe fn __static_init_ChronalVortex_56() -> ChronalVortex_56_SyncCell<ChronalVortexClass> {
    ChronalVortex_56_SyncCell(unsafe {  <ChronalVortexClass>::default()
    })
}

/// The static, initialised exactly once.
pub static ChronalVortex_56: std::sync::OnceLock<ChronalVortex_56_SyncCell<ChronalVortexClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_56_get() -> &'static ChronalVortexClass {
    &ChronalVortex_56.get_or_init(|| unsafe { __static_init_ChronalVortex_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_56_get_mut() -> &'static mut ChronalVortexClass {
    let cell = ChronalVortex_56.get_or_init(|| unsafe { __static_init_ChronalVortex_56() });
    &mut (*(cell as *const ChronalVortex_56_SyncCell<ChronalVortexClass> as *mut ChronalVortex_56_SyncCell<ChronalVortexClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_57_SyncCell<T> {}
unsafe impl<T> Send for Special_57_SyncCell<T> {}

unsafe fn __static_init_Special_57() -> Special_57_SyncCell<SpecialClass> {
    Special_57_SyncCell(unsafe {  <SpecialClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Special_57: std::sync::OnceLock<Special_57_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_57_get() -> &'static SpecialClass {
    &Special_57.get_or_init(|| unsafe { __static_init_Special_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_57_get_mut() -> &'static mut SpecialClass {
    let cell = Special_57.get_or_init(|| unsafe { __static_init_Special_57() });
    &mut (*(cell as *const Special_57_SyncCell<SpecialClass> as *mut Special_57_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_52_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_52_SyncCell<T> {}
unsafe impl<T> Send for Rule_52_SyncCell<T> {}

unsafe fn __static_init_Rule_52() -> Rule_52_SyncCell<RulesClass> {
    Rule_52_SyncCell(unsafe {
    {
        let mut __v: RulesClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_52: std::sync::OnceLock<Rule_52_SyncCell<RulesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_52_get() -> &'static RulesClass {
    &Rule_52.get_or_init(|| unsafe { __static_init_Rule_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_52_get_mut() -> &'static mut RulesClass {
    let cell = Rule_52.get_or_init(|| unsafe { __static_init_Rule_52() });
    &mut (*(cell as *const Rule_52_SyncCell<RulesClass> as *mut Rule_52_SyncCell<RulesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateData_58_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateData_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateData_58_SyncCell<T> {}
unsafe impl<T> Send for CrateData_58_SyncCell<T> {}

unsafe fn __static_init_CrateData_58() -> CrateData_58_SyncCell<[i32; 18]> {
    CrateData_58_SyncCell(unsafe {  [0_i32; 18]
    })
}

/// The static, initialised exactly once.
pub static CrateData_58: std::sync::OnceLock<CrateData_58_SyncCell<[i32; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateData_58_get() -> &'static [i32; 18] {
    &CrateData_58.get_or_init(|| unsafe { __static_init_CrateData_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateData_58_get_mut() -> &'static mut [i32; 18] {
    let cell = CrateData_58.get_or_init(|| unsafe { __static_init_CrateData_58() });
    &mut (*(cell as *const CrateData_58_SyncCell<[i32; 18]> as *mut CrateData_58_SyncCell<[i32; 18]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateNames_59_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateNames_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateNames_59_SyncCell<T> {}
unsafe impl<T> Send for CrateNames_59_SyncCell<T> {}

unsafe fn __static_init_CrateNames_59() -> CrateNames_59_SyncCell<[*const c_char; 18]> {
    CrateNames_59_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static CrateNames_59: std::sync::OnceLock<CrateNames_59_SyncCell<[*const c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateNames_59_get() -> &'static [*const c_char; 18] {
    &CrateNames_59.get_or_init(|| unsafe { __static_init_CrateNames_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateNames_59_get_mut() -> &'static mut [*const c_char; 18] {
    let cell = CrateNames_59.get_or_init(|| unsafe { __static_init_CrateNames_59() });
    &mut (*(cell as *const CrateNames_59_SyncCell<[*const c_char; 18]> as *mut CrateNames_59_SyncCell<[*const c_char; 18]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateShares_60_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateShares_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateShares_60_SyncCell<T> {}
unsafe impl<T> Send for CrateShares_60_SyncCell<T> {}

unsafe fn __static_init_CrateShares_60() -> CrateShares_60_SyncCell<[i32; 18]> {
    CrateShares_60_SyncCell(unsafe {  [0_i32; 18]
    })
}

/// The static, initialised exactly once.
pub static CrateShares_60: std::sync::OnceLock<CrateShares_60_SyncCell<[i32; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateShares_60_get() -> &'static [i32; 18] {
    &CrateShares_60.get_or_init(|| unsafe { __static_init_CrateShares_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateShares_60_get_mut() -> &'static mut [i32; 18] {
    let cell = CrateShares_60.get_or_init(|| unsafe { __static_init_CrateShares_60() });
    &mut (*(cell as *const CrateShares_60_SyncCell<[i32; 18]> as *mut CrateShares_60_SyncCell<[i32; 18]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateAnims_61_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateAnims_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateAnims_61_SyncCell<T> {}
unsafe impl<T> Send for CrateAnims_61_SyncCell<T> {}

unsafe fn __static_init_CrateAnims_61() -> CrateAnims_61_SyncCell<[AnimType; 18]> {
    CrateAnims_61_SyncCell(unsafe {  [(0 as c_char); 18]
    })
}

/// The static, initialised exactly once.
pub static CrateAnims_61: std::sync::OnceLock<CrateAnims_61_SyncCell<[AnimType; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateAnims_61_get() -> &'static [AnimType; 18] {
    &CrateAnims_61.get_or_init(|| unsafe { __static_init_CrateAnims_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateAnims_61_get_mut() -> &'static mut [AnimType; 18] {
    let cell = CrateAnims_61.get_or_init(|| unsafe { __static_init_CrateAnims_61() });
    &mut (*(cell as *const CrateAnims_61_SyncCell<[AnimType; 18]> as *mut CrateAnims_61_SyncCell<[AnimType; 18]>)).0
}
pub unsafe fn Anim_From_Name_79(mut name: *const c_char) -> AnimType {
    (*StubRecord_43_get_mut())
        .AnimFromNameCalls
        .postfix_inc();
    if (name).is_null() {
        return AnimType_ANIM_NONE;
    }
    if ((cnc_strcasecmp(name, c"FBALL1".as_ptr())) == (0)) {
        return AnimType_ANIM_FBALL1;
    }
    if ((cnc_strcasecmp(name, c"FBALL_FADE".as_ptr())) == (0)) {
        return AnimType_ANIM_FBALL_FADE;
    }
    if ((cnc_strcasecmp(name, c"FRAG1".as_ptr())) == (0)) {
        return AnimType_ANIM_FRAG1;
    }
    if ((cnc_strcasecmp(name, c"VEH_HIT1".as_ptr())) == (0)) {
        return AnimType_ANIM_VEH_HIT1;
    }
    if ((cnc_strcasecmp(name, c"VEH_HIT2".as_ptr())) == (0)) {
        return AnimType_ANIM_VEH_HIT2;
    }
    if ((cnc_strcasecmp(name, c"VEH_HIT3".as_ptr())) == (0)) {
        return AnimType_ANIM_VEH_HIT3;
    }
    if ((cnc_strcasecmp(name, c"ART_EXP1".as_ptr())) == (0)) {
        return AnimType_ANIM_ART_EXP1;
    }
    return AnimType_ANIM_NONE;
}
pub unsafe fn Owner_From_Name_80(mut text: *const c_char) -> i32 {
    (*StubRecord_43_get_mut())
        .OwnerFromNameCalls
        .postfix_inc();
    if (text).is_null() {
        return 0;
    }
    if ((cnc_strcasecmp(text, c"Allies".as_ptr())) == (0)) {
        return (((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
            | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
            | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
            | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
            | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
            | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
            | ((1_i64) << (HousesType_HOUSE_GOOD as i32))) as i32);
    }
    if ((cnc_strcasecmp(text, c"Soviet".as_ptr())) == (0)) {
        return (((((1_i64) << (HousesType_HOUSE_USSR as i32))
            | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
            | ((1_i64) << (HousesType_HOUSE_BAD as i32))) as i32);
    }
    if ((cnc_strcasecmp(text, c"Others".as_ptr())) == (0)) {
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
pub unsafe fn strtrim_81(mut buffer: *mut c_char) {
    (*StubRecord_43_get_mut())
        .StrTrimCalls
        .postfix_inc();
    if (buffer).is_null() {
        return;
    }
    let mut start: *mut c_char = buffer;
    'loop_: while (((*start) as i32) != (0))
        && ((((*start) as i32) == ((' ' as c_char) as i32))
            || (((*start) as i32) == (('\t' as c_char) as i32)))
    {
        start.postfix_inc();
    }
    let mut end: *mut c_char = start.offset((cnc_strlen((start).cast_const())) as isize);
    'loop_: while ((end) > (start))
        && ((((*end.offset((-1_i32) as isize)) as i32) == ((' ' as c_char) as i32))
            || (((*end.offset((-1_i32) as isize)) as i32) == (('\t' as c_char) as i32)))
    {
        end.postfix_dec();
    }
    {
        let mut __tmp_0 = { (buffer as *mut c_void) };
        let mut __tmp_1 = { (start as *const c_void) };
        let mut __tmp_2 = {
            ((((end as usize - start as usize) / ::std::mem::size_of::<c_char>()) as i64)
                as usize)
        };
        if __tmp_2 != 0 {
            ::std::ptr::copy(__tmp_1, __tmp_0, __tmp_2)
        }
        __tmp_0
    };
    (*buffer.offset(
        (((end as usize - start as usize) / ::std::mem::size_of::<c_char>()) as i64) as isize,
    )) = (0 as c_char);
}
pub unsafe fn _Scale_To_256_82(mut val: i32) -> i32 {
    {
        let mut __tmp_0: fixed = std::mem::zeroed();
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
    mut section: *const c_char,
) {
    if (unsafe { CCINIClass::Is_Present_1(&raw const (*ini), section) }) {
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"FirePower".as_ptr(),
                    1,
                )
            });
            (*diff).FirepowerBias = _arg0;
        });
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"Groundspeed".as_ptr(),
                    1,
                )
            });
            (*diff).GroundspeedBias = _arg0;
        });
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"Airspeed".as_ptr(),
                    1,
                )
            });
            (*diff).AirspeedBias = _arg0;
        });
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"Armor".as_ptr(),
                    1,
                )
            });
            (*diff).ArmorBias = _arg0;
        });
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"ROF".as_ptr(),
                    1,
                )
            });
            (*diff).ROFBias = _arg0;
        });
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"Cost".as_ptr(),
                    1,
                )
            });
            (*diff).CostBias = _arg0;
        });
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            (unsafe {
                CCINIClass::Get_Fixed_7(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"RepairDelay".as_ptr(),
                    c".02".as_ptr(),
                )
            });
            (*diff).RepairDelay = _arg0;
        });
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            (unsafe {
                CCINIClass::Get_Fixed_7(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"BuildDelay".as_ptr(),
                    c".03".as_ptr(),
                )
            });
            (*diff).BuildDelay = _arg0;
        });
        (*diff).set_IsBuildSlowdown( ((unsafe {
            CCINIClass::Get_Bool(&raw const (*ini), section, c"BuildSlowdown".as_ptr(), false)
        }) as u32));
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            (unsafe {
                CCINIClass::Get_Fixed_6(
                    &raw const (*ini),
                    &raw mut _arg0,
                    section,
                    c"BuildTime".as_ptr(),
                    1,
                )
            });
            (*diff).BuildSpeedBias = _arg0;
        });
        (*diff).set_IsWallDestroyer( ((unsafe {
            CCINIClass::Get_Bool(&raw const (*ini), section, c"DestroyWalls".as_ptr(), true)
        }) as u32));
        (*diff).set_IsContentScan( ((unsafe {
            CCINIClass::Get_Bool(&raw const (*ini), section, c"ContentScan".as_ptr(), false)
        }) as u32));
    }
}
impl RulesClass {
    /// `RULES.CPP`'s default constructor, body verbatim.
    pub unsafe fn construct(this: *mut Self) {
        fixed::construct_4(&raw mut (*this).TurboBoost, c"1.5".as_ptr());
        fixed::construct_1(&raw mut (*this).AttackInterval, 3);
        fixed::construct_1(&raw mut (*this).AttackDelay, 5);
        std::ptr::write(&raw mut (*this).PowerEmergencyFraction, std::ptr::read(&raw const *_3_4_26_get()));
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
        std::ptr::write(&raw mut (*this).ExplosionSpread, std::ptr::read(&raw const *_1_2_23_get()));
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
        std::ptr::write(&raw mut (*this).BaseDefenseDelay, std::ptr::read(&raw const *_1_4_25_get()));
        (&raw mut (*this).SuspendPriority).write(20);
        fixed::construct_1(&raw mut (*this).SuspendDelay, 2);
        std::ptr::write(&raw mut (*this).SurvivorFraction, std::ptr::read(&raw const *_1_2_23_get()));
        fixed::construct_4(&raw mut (*this).ReloadRate, c".05".as_ptr());
        fixed::construct_1(&raw mut (*this).AutocreateTime, 5);
        fixed::construct_4(&raw mut (*this).BuildupTime, c".05".as_ptr());
        (&raw mut (*this).OreDumpRate).write(2);
        (&raw mut (*this).AtomDamage).write(1000);
        (&raw mut (*this).Diff).write(std::array::from_fn::<_, 3, _>(|_| std::mem::zeroed::<DifficultyClass>()));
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
        std::ptr::write(&raw mut (*this).ProneDamageBias, std::ptr::read(&raw const *_1_2_23_get()));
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
        std::ptr::write(&raw mut (*this).RepairPercent, std::ptr::read(&raw const *_1_4_25_get()));
        (&raw mut (*this).URepairStep).write(5);
        std::ptr::write(&raw mut (*this).URepairPercent, std::ptr::read(&raw const *_1_4_25_get()));
        fixed::construct_4(&raw mut (*this).RepairRate, c".016".as_ptr());
        fixed::construct_1(&raw mut (*this).ConditionGreen, 1);
        std::ptr::write(&raw mut (*this).ConditionYellow, std::ptr::read(&raw const *_1_2_23_get()));
        std::ptr::write(&raw mut (*this).ConditionRed, std::ptr::read(&raw const *_1_4_25_get()));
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
        std::ptr::write(&raw mut (*this).RefundPercent, std::ptr::read(&raw const *_1_2_23_get()));
        std::ptr::write(&raw mut (*this).IronCurtainDuration, std::ptr::read(&raw const *_1_2_23_get()));
        (&raw mut (*this).BridgeStrength).write(1000);
        fixed::construct_1(&raw mut (*this).BuildSpeedBias, 1);
        fixed::construct_4(&raw mut (*this).C4Delay, c".03".as_ptr());
        (&raw mut (*this).RepairThreshhold).write(1000);
        fixed::construct_4(&raw mut (*this).PathDelay, c".016".as_ptr());
        std::ptr::write(&raw mut (*this).MovieTime, std::ptr::read(&raw const *_1_4_25_get()));
        (&raw mut (*this).ChronoTechLevel).write(1);
        (&raw mut (*this).TiberiumShortScan).write(1536_u16);
        (&raw mut (*this).TiberiumLongScan).write(8192_u16);
        (&raw mut (*this).HealthBarDisplayMode).write(RulesClass_eHealthBarDisplayMode_HB_SELECTED);
        (&raw mut (*this).ResourceBarDisplayMode)
            .write(RulesClass_eResourceBarDisplayMode_RB_SELECTED);
    }
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            let mut __v: RulesClass = std::mem::zeroed();
            RulesClass::construct(&raw mut __v);
            __v
        }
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
pub unsafe fn General(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*GENERAL_84_get_mut()),
            )
        }) {
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).TurboBoost);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"TurboBoost".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).TurboBoost = _arg0;
            });
            (*this).BadgerBombCount = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"BadgerBombCount".as_ptr(),
                    (*this).BadgerBombCount,
                )
            });
            (*this).IsCurleyShuffle = (unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"CurleyShuffle".as_ptr(),
                    (*this).IsCurleyShuffle,
                )
            });
            (*this).IsFlashLowPower = (unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"FlashLowPower".as_ptr(),
                    (*this).IsFlashLowPower,
                )
            });
            (*this).IsChronoKill = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"ChronoKillCargo".as_ptr(),
                    ((*this).IsChronoKill != 0),
                )
            }) as u32);
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).ChronoDuration);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"ChronoDuration".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).ChronoDuration = _arg0;
            });
            (*this).IsFineDifficulty = (unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"FineDiffControl".as_ptr(),
                    (*this).IsFineDifficulty,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).WaterCrateChance);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"WaterCrateChance".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).WaterCrateChance = _arg0;
            });
            (*this).SoloCrateMoney = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"SoloCrateMoney".as_ptr(),
                    (*this).SoloCrateMoney,
                )
            });
            (*this).ParaBombTechLevel = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"ParabombTech".as_ptr(),
                    (*this).ParaBombTechLevel,
                )
            });
            (*this).GPSTechLevel = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"GPSTechLevel".as_ptr(),
                    (*this).GPSTechLevel,
                )
            });
            (*this).UnitCrateType = (unsafe {
                CCINIClass::Get_UnitType(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"UnitCrateType".as_ptr(),
                    (*this).UnitCrateType,
                )
            });
            {
                let mut __tmp_1: fixed = std::mem::zeroed();
                (*this).IsExplosiveHarvester = (unsafe {
                    fixed::to_u32(
                        &(*{
                            (unsafe {
                                CCINIClass::Get_Fixed_6(
                                    &raw const (*ini),
                                    &raw mut __tmp_1,
                                    (*GENERAL_84_get_mut()),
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
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).GapRegenInterval);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"GapRegenInterval".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).GapRegenInterval = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).TeamDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"TeamDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).TeamDelay = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).CloakDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"SubmergeDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).CloakDelay = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).GameSpeedBias);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"GameSpeedBias".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).GameSpeedBias = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).NervousBias);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"BaseBias".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).NervousBias = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).ExplosionSpread);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"ExpSpread".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).ExplosionSpread = _arg0;
            });
            (*this).SupressRadius = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"FireSupress".as_ptr(),
                    (*this).SupressRadius,
                )
            });
            (*this).ParaInfantryTechLevel = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"ParaTech".as_ptr(),
                    (*this).ParaInfantryTechLevel,
                )
            });
            (*this).SpyPlaneTechLevel = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"SpyPlaneTech".as_ptr(),
                    (*this).SpyPlaneTechLevel,
                )
            });
            (*this).SilverCrate = (unsafe {
                CCINIClass::Get_CrateType(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"SilverCrate".as_ptr(),
                    (*this).SilverCrate,
                )
            });
            (*this).WoodCrate = (unsafe {
                CCINIClass::Get_CrateType(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"WoodCrate".as_ptr(),
                    (*this).WoodCrate,
                )
            });
            (*this).WaterCrate = (unsafe {
                CCINIClass::Get_CrateType(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"WaterCrate".as_ptr(),
                    (*this).WaterCrate,
                )
            });
            (*this).CrateMinimum = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"CrateMinimum".as_ptr(),
                    (*this).CrateMinimum,
                )
            });
            (*this).CrateMaximum = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"CrateMaximum".as_ptr(),
                    (*this).CrateMaximum,
                )
            });
            (*this).IsScatter = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"PlayerScatter".as_ptr(),
                    ((*this).IsScatter != 0),
                )
            }) as u32);
            (*this).IsSmartDefense = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"PlayerReturnFire".as_ptr(),
                    ((*this).IsSmartDefense != 0),
                )
            }) as u32);
            (*this).IsAutoCrush = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"PlayerAutoCrush".as_ptr(),
                    ((*this).IsAutoCrush != 0),
                )
            }) as u32);
            (*this).IsNamed = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"NamedCivilians".as_ptr(),
                    ((*this).IsNamed != 0),
                )
            }) as u32);
            (*this).IsTGrowth = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"OreGrows".as_ptr(),
                    ((*this).IsTGrowth != 0),
                )
            }) as u32);
            (*this).IsTSpread = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"OreSpreads".as_ptr(),
                    ((*this).IsTSpread != 0),
                )
            }) as u32);
            (*this).IsMineAware = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"MineAware".as_ptr(),
                    ((*this).IsMineAware != 0),
                )
            }) as u32);
            (*this).IsTreeTarget = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"TreeTargeting".as_ptr(),
                    ((*this).IsTreeTarget != 0),
                )
            }) as u32);
            (*this).IsSeparate = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"SeparateAircraft".as_ptr(),
                    ((*this).IsSeparate != 0),
                )
            }) as u32);
            (*this).DropZoneRadius = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"DropZoneRadius".as_ptr(),
                    (*this).DropZoneRadius,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).MessageDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"MessageDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).MessageDelay = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).SavourDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"SavourDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).SavourDelay = _arg0;
            });
            (*this).AVMineDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"AVMineDamage".as_ptr(),
                    (*this).AVMineDamage,
                )
            });
            (*this).APMineDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"APMineDamage".as_ptr(),
                    (*this).APMineDamage,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).BaseDefenseDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"BaseDefenseDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).BaseDefenseDelay = _arg0;
            });
            (*this).SuspendPriority = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"SuspendPriority".as_ptr(),
                    (*this).SuspendPriority,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).SuspendDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"SuspendDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).SuspendDelay = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).SurvivorFraction);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"SurvivorRate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).SurvivorFraction = _arg0;
            });
            (*this).RadarJamRadius = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"RadarJamRadius".as_ptr(),
                    (*this).RadarJamRadius,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).ReloadRate);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"ReloadRate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).ReloadRate = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).RandomAnimateTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"IdleActionFrequency".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).RandomAnimateTime = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).BuildupTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"BuildupTime".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).BuildupTime = _arg0;
            });
            (*this).OreDumpRate = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"OreTruckRate".as_ptr(),
                    (*this).OreDumpRate,
                )
            });
            (*this).AtomDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"AtomDamage".as_ptr(),
                    (*this).AtomDamage,
                )
            });
            (*this).BailCount = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"BailCount".as_ptr(),
                    (*this).BailCount,
                )
            });
            (*this).BallisticScatter = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"BallisticScatter".as_ptr(),
                    (*this).BallisticScatter,
                )
            });
            (*this).BridgeStrength = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"BridgeStrength".as_ptr(),
                    (*this).BridgeStrength,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).BuildSpeedBias);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"BuildSpeed".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).BuildSpeedBias = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                fixed::construct_1(&raw mut _arg0, 1);
                (*this).ConditionGreen = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).ConditionRed);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"ConditionRed".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).ConditionRed = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).ConditionYellow);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"ConditionYellow".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).ConditionYellow = _arg0;
            });
            (*this).CrateRadius = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"CrateRadius".as_ptr(),
                    (*this).CrateRadius,
                )
            });
            (*this).CrushDistance = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"Crush".as_ptr(),
                    (*this).CrushDistance,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).DamageDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"DamageDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).DamageDelay = _arg0;
            });
            (*this).GapShroudRadius = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"GapRadius".as_ptr(),
                    (*this).GapShroudRadius,
                )
            });
            (*this).GemValue = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"GemValue".as_ptr(),
                    (*this).GemValue,
                )
            });
            (*this).GoldValue = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"GoldValue".as_ptr(),
                    (*this).GoldValue,
                )
            });
            (*this).Gravity = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"Gravity".as_ptr(),
                    (*this).Gravity,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).GrowthRate);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"GrowthRate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).GrowthRate = _arg0;
            });
            (*this).HomingScatter = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"HomingScatter".as_ptr(),
                    (*this).HomingScatter,
                )
            });
            (*this).Incoming = (unsafe {
                CCINIClass::Get_MPHType(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"Incoming".as_ptr(),
                    MPHType_MPH_IMMOBILE,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).IronCurtainDuration);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"IronCurtain".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).IronCurtainDuration = _arg0;
            });
            (*this).IsAllyReveal = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"AllyReveal".as_ptr(),
                    ((*this).IsAllyReveal != 0),
                )
            }) as u32);
            (*this).IsMCVDeploy = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"MCVUndeploy".as_ptr(),
                    ((*this).IsMCVDeploy != 0),
                )
            }) as u32);
            (*this).MaxDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"MaxDamage".as_ptr(),
                    (*this).MaxDamage,
                )
            });
            (*this).MinDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"MinDamage".as_ptr(),
                    (*this).MinDamage,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).ProneDamageBias);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"ProneDamage".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).ProneDamageBias = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).QuakeDamagePercent);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"QuakeDamage".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).QuakeDamagePercent = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).QuakeChance);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"QuakeChance".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).QuakeChance = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).RefundPercent);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"RefundPercent".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).RefundPercent = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).RepairPercent);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"RepairPercent".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).RepairPercent = _arg0;
            });
            (*this).RepairStep = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"RepairStep".as_ptr(),
                    (*this).RepairStep,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).URepairPercent);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"URepairPercent".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).URepairPercent = _arg0;
            });
            (*this).URepairStep = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"URepairStep".as_ptr(),
                    (*this).URepairStep,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).RepairRate);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"RepairRate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).RepairRate = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).ShroudRate);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"ShroudRate".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).ShroudRate = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).SpeakDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"SpeakDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).SpeakDelay = _arg0;
            });
            (*this).StrayDistance = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"Stray".as_ptr(),
                    (*this).StrayDistance,
                )
            });
            (*this).CloseEnoughDistance = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"CloseEnough".as_ptr(),
                    (*this).CloseEnoughDistance,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).TimerWarning);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"TimerWarning".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).TimerWarning = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).MovieTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"MovieTime".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).MovieTime = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).C4Delay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"C4Delay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).C4Delay = _arg0;
            });
            (*this).ChronoTechLevel = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"ChronoTechLevel".as_ptr(),
                    (*this).ChronoTechLevel,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).CrateTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"CrateRegen".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).CrateTime = _arg0;
            });
            (*this).VortexRange = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"VortexRange".as_ptr(),
                    (*this).VortexRange,
                )
            });
            (*this).VortexSpeed = ((unsafe {
                _Scale_To_256_82(
                    (unsafe {
                        CCINIClass::Get_Int(
                            &raw const (*ini),
                            (*GENERAL_84_get_mut()),
                            c"VortexSpeed".as_ptr(),
                            ((*this).VortexSpeed as i32),
                        )
                    }),
                )
            }) as MPHType);
            (*this).VortexDamage = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*GENERAL_84_get_mut()),
                    c"VortexDamage".as_ptr(),
                    (*this).VortexDamage,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).VortexChance);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*GENERAL_84_get_mut()),
                        c"VortexChance".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).VortexChance = _arg0;
            });
            (unsafe {
                ChronalVortexClass::Set_Range(
                    &raw mut (*ChronalVortex_56_get_mut()),
                    (((*this).VortexRange as i32) / (256)),
                )
            });
            (unsafe {
                ChronalVortexClass::Set_Speed(
                    &raw mut (*ChronalVortex_56_get_mut()),
                    (*this).VortexSpeed,
                )
            });
            (unsafe {
                ChronalVortexClass::Set_Damage(
                    &raw mut (*ChronalVortex_56_get_mut()),
                    (*this).VortexDamage,
                )
            });
            return (true);
        }
        return (false);
    }
pub unsafe fn MPlayer(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*MPLAYER_85_get_mut()),
            )
        }) {
            (*this).MPDefaultMoney = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MPLAYER_85_get_mut()),
                    c"Money".as_ptr(),
                    (*this).MPDefaultMoney,
                )
            });
            (*this).MPMaxMoney = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MPLAYER_85_get_mut()),
                    c"MaxMoney".as_ptr(),
                    (*this).MPMaxMoney,
                )
            });
            (*this).IsMPShadowGrow = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*MPLAYER_85_get_mut()),
                    c"ShadowGrow".as_ptr(),
                    ((*this).IsMPShadowGrow != 0),
                )
            }) as u32);
            (*this).IsMPBasesOn = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*MPLAYER_85_get_mut()),
                    c"Bases".as_ptr(),
                    ((*this).IsMPBasesOn != 0),
                )
            }) as u32);
            (*this).IsMPTiberiumGrow = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*MPLAYER_85_get_mut()),
                    c"OreGrows".as_ptr(),
                    ((*this).IsMPTiberiumGrow != 0),
                )
            }) as u32);
            (*this).IsMPCrates = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*MPLAYER_85_get_mut()),
                    c"Crates".as_ptr(),
                    ((*this).IsMPCrates != 0),
                )
            }) as u32);
            (*this).IsMPCaptureTheFlag = ((unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*MPLAYER_85_get_mut()),
                    c"CaptureTheFlag".as_ptr(),
                    ((*this).IsMPCaptureTheFlag != 0),
                )
            }) as u32);
            return (true);
        }
        return (false);
    }
pub unsafe fn Recharge(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*RECHARGE_86_get_mut()),
            )
        }) {
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).SonarTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*RECHARGE_86_get_mut()),
                        c"Sonar".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).SonarTime = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).ChronoTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*RECHARGE_86_get_mut()),
                        c"Chrono".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).ChronoTime = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).ParaBombTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*RECHARGE_86_get_mut()),
                        c"ParaBomb".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).ParaBombTime = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).ParaInfantryTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*RECHARGE_86_get_mut()),
                        c"Paratrooper".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).ParaInfantryTime = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).SpyTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*RECHARGE_86_get_mut()),
                        c"SpyPlane".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).SpyTime = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).IronCurtainTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*RECHARGE_86_get_mut()),
                        c"IronCurtain".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).IronCurtainTime = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).GPSTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*RECHARGE_86_get_mut()),
                        c"GPS".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).GPSTime = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).NukeTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*RECHARGE_86_get_mut()),
                        c"Nuke".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).NukeTime = _arg0;
            });
            return (true);
        }
        return (false);
    }
pub unsafe fn Heap_Maximums(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*MAXIMUMS_87_get_mut()),
            )
        }) {
            (*this).MaxPlayers = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Players".as_ptr(),
                    (*this).MaxPlayers,
                )
            });
            (*this).AircraftMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Aircraft".as_ptr(),
                    (*this).AircraftMax,
                )
            });
            (*this).AnimMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Anim".as_ptr(),
                    (*this).AnimMax,
                )
            });
            (*this).BuildingMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Building".as_ptr(),
                    (*this).BuildingMax,
                )
            });
            (*this).BulletMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Bullet".as_ptr(),
                    (*this).BulletMax,
                )
            });
            (*this).FactoryMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Factory".as_ptr(),
                    (*this).FactoryMax,
                )
            });
            (*this).InfantryMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Infantry".as_ptr(),
                    (*this).InfantryMax,
                )
            });
            (*this).OverlayMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Overlay".as_ptr(),
                    (*this).OverlayMax,
                )
            });
            (*this).SmudgeMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Smudge".as_ptr(),
                    (*this).SmudgeMax,
                )
            });
            (*this).TeamMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Team".as_ptr(),
                    (*this).TeamMax,
                )
            });
            (*this).TeamTypeMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"TeamType".as_ptr(),
                    (*this).TeamTypeMax,
                )
            });
            (*this).TemplateMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Template".as_ptr(),
                    (*this).TemplateMax,
                )
            });
            (*this).TerrainMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Terrain".as_ptr(),
                    (*this).TerrainMax,
                )
            });
            (*this).TriggerMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Trigger".as_ptr(),
                    (*this).TriggerMax,
                )
            });
            (*this).UnitMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Unit".as_ptr(),
                    (*this).UnitMax,
                )
            });
            (*this).VesselMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Vessel".as_ptr(),
                    (*this).VesselMax,
                )
            });
            (*this).ProjectileMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Projectile".as_ptr(),
                    (*this).ProjectileMax,
                )
            });
            (*this).WeaponMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Weapon".as_ptr(),
                    (*this).WeaponMax,
                )
            });
            (*this).WarheadMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
                    c"Warhead".as_ptr(),
                    (*this).WarheadMax,
                )
            });
            (*this).TrigTypeMax = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*MAXIMUMS_87_get_mut()),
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
                &raw mut (*Warheads_44_get_mut()),
                (*this).WarheadMax,
            )
        });
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WarheadTypeClass::construct_1(__p, c"SA".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WarheadTypeClass::construct_1(__p, c"HE".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WarheadTypeClass::construct_1(__p, c"AP".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WarheadTypeClass::construct_1(__p, c"Fire".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WarheadTypeClass::construct_1(__p, c"HollowPoint".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WarheadTypeClass::construct_1(__p, c"Super".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WarheadTypeClass::construct_1(__p, c"Organic".as_ptr());
            __p
        };
        {
            let __p: *mut WarheadTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WarheadTypeClass::construct_1(__p, c"Nuke".as_ptr());
            __p
        };
        (unsafe {
            Weapons_Heap::Set_Heap(
                &raw mut (*Weapons_45_get_mut()),
                (*this).WeaponMax,
            )
        });
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Colt45".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"ZSU-23".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Vulcan".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Maverick".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Camera".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"FireballLauncher".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Sniper".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"ChainGun".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Pistol".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"M1Carbine".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Dragon".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Hellfire".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Grenade".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"75mm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"90mm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"105mm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"120mm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"TurretGun".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"MammothTusk".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"155mm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"M60mg".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Napalm".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"TeslaZap".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Nike".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"8Inch".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Stinger".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"TorpTube".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"2Inch".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"DepthCharge".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"ParaBomb".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"DogJaw".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Heal".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"SCUD".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"Flamer".as_ptr());
            __p
        };
        {
            let __p: *mut WeaponTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            WeaponTypeClass::construct_1(__p, c"RedEye".as_ptr());
            __p
        };
        return (true);
    }
pub unsafe fn AI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*AI_88_get_mut()),
            )
        }) {
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).AttackInterval);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"AttackInterval".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).AttackInterval = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).AttackDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"AttackDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).AttackDelay = _arg0;
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).PatrolTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"PatrolScan".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).PatrolTime = _arg0;
            });
            (*this).RepairThreshhold = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"CreditReserve".as_ptr(),
                    (*this).RepairThreshhold,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).PathDelay);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"PathDelay".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).PathDelay = _arg0;
            });
            (*this).TiberiumShortScan = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"OreNearScan".as_ptr(),
                    (*this).TiberiumShortScan,
                )
            });
            (*this).TiberiumLongScan = (unsafe {
                CCINIClass::Get_Lepton(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"OreFarScan".as_ptr(),
                    (*this).TiberiumLongScan,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).AutocreateTime);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"AutocreateTime".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).AutocreateTime = _arg0;
            });
            (*this).InfantryReserve = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"InfantryReserve".as_ptr(),
                    (*this).InfantryReserve,
                )
            });
            (*this).InfantryBaseMult = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"InfantryBaseMult".as_ptr(),
                    (*this).InfantryBaseMult,
                )
            });
            (*this).PowerSurplus = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"PowerSurplus".as_ptr(),
                    (*this).PowerSurplus,
                )
            });
            (*this).BaseSizeAdd = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"BaseSizeAdd".as_ptr(),
                    (*this).BaseSizeAdd,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).RefineryRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"RefineryRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).RefineryRatio = _arg0;
            });
            (*this).RefineryLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"RefineryLimit".as_ptr(),
                    (*this).RefineryLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).BarracksRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"BarracksRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).BarracksRatio = _arg0;
            });
            (*this).BarracksLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"BarracksLimit".as_ptr(),
                    (*this).BarracksLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).WarRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"WarRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).WarRatio = _arg0;
            });
            (*this).WarLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"WarLimit".as_ptr(),
                    (*this).WarLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).DefenseRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"DefenseRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).DefenseRatio = _arg0;
            });
            (*this).DefenseLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"DefenseLimit".as_ptr(),
                    (*this).DefenseLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).AARatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"AARatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).AARatio = _arg0;
            });
            (*this).AALimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"AALimit".as_ptr(),
                    (*this).AALimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).TeslaRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"TeslaRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).TeslaRatio = _arg0;
            });
            (*this).TeslaLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"TeslaLimit".as_ptr(),
                    (*this).TeslaLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).HelipadRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"HelipadRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).HelipadRatio = _arg0;
            });
            (*this).HelipadLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"HelipadLimit".as_ptr(),
                    (*this).HelipadLimit,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).AirstripRatio);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"AirstripRatio".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).AirstripRatio = _arg0;
            });
            (*this).AirstripLimit = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"AirstripLimit".as_ptr(),
                    (*this).AirstripLimit,
                )
            });
            (*this).IsCompEasyBonus = (unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"CompEasyBonus".as_ptr(),
                    (*this).IsCompEasyBonus,
                )
            });
            (*this).IsComputerParanoid = (unsafe {
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    (*AI_88_get_mut()),
                    c"Paranoid".as_ptr(),
                    (*this).IsComputerParanoid,
                )
            });
            (unsafe {
                let mut _arg0: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _defvalue: fixed = std::mem::zeroed();
                    std::ptr::write(&raw mut _defvalue, (*this).PowerEmergencyFraction);
                    CCINIClass::Get_Fixed_5(
                        &raw const (*ini),
                        &raw mut _arg0,
                        (*AI_88_get_mut()),
                        c"PowerEmergency".as_ptr(),
                        &mut _defvalue,
                    )
                });
                (*this).PowerEmergencyFraction = _arg0;
            });
            return (true);
        }
        return (false);
    }
pub unsafe fn Powerups(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*POWERUPS_89_get_mut()),
            )
        }) {
            {
                let mut crate_: CrateType = CrateType_CRATE_FIRST;
                'loop_: while ((crate_ as i32) < (CrateType_CRATE_COUNT as i32)) {
                    'for_body: {
                        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
                        if ((unsafe {
                            let _buffer: *mut c_char = buffer.as_mut_ptr();
                            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                            CCINIClass::Get_String(
                                &raw const (*ini),
                                (*POWERUPS_89_get_mut()),
                                (*CrateNames_59_get_mut())
                                    [(crate_) as usize],
                                c"0,NONE".as_ptr(),
                                _buffer,
                                _size,
                            )
                        }) != 0)
                        {
                            let mut token: *mut c_char =
                                (unsafe { strtok_90(buffer.as_mut_ptr(), c",".as_ptr()) });
                            if !(token).is_null() {
                                (unsafe { strtrim_81(token) });
                                (*CrateShares_60_get_mut())
                                    [(crate_) as usize] =
                                    (unsafe { cnc_atoi((token).cast_const()) });
                            }
                            token = (unsafe { strtok_90(std::ptr::null_mut(), c",".as_ptr()) });
                            if !(token).is_null() {
                                (unsafe { strtrim_81(token) });
                                (*CrateAnims_61_get_mut())
                                    [(crate_) as usize] =
                                    (unsafe { Anim_From_Name_79((token).cast_const()) });
                            }
                            token = (unsafe { strtok_90(std::ptr::null_mut(), c",".as_ptr()) });
                            if !((token).is_null()) {
                                if !((cnc_strpbrk(token, c".%".as_ptr())).is_null()) {
                                    {
                                        let mut __tmp_2: fixed = std::mem::zeroed();
                                        (*CrateData_58_get_mut())[(crate_) as usize] = (unsafe {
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
                                    (*CrateData_58_get_mut())[(crate_) as usize] =
                                        (unsafe { cnc_atoi((token).cast_const()) });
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
pub unsafe fn Land_Types(this: *mut Self, ini: *mut CCINIClass) -> bool {
        {
            let mut land: LandType = LandType_LAND_FIRST;
            'loop_: while ((land as i32) < (LandType_LAND_COUNT as i32)) {
                'for_body: {
                    let mut gptr: *mut GroundType =
                        (&mut (*Ground_53_get_mut())
                            [(land) as usize] as *mut GroundType);
                    if (unsafe {
                        CCINIClass::Is_Present_1(
                            &raw const (*ini),
                            (*_lands_91_get_mut())
                                [(land) as usize],
                        )
                    }) {
                        (unsafe {
                            let mut _arg0: fixed = std::mem::zeroed();
                            (unsafe {
                                CCINIClass::Get_Fixed_6(
                                    &raw const (*ini),
                                    &raw mut _arg0,
                                    (*_lands_91_get_mut())
                                        [(land) as usize],
                                    c"Foot".as_ptr(),
                                    1,
                                )
                            });
                            (*gptr).Cost[(SpeedType_SPEED_FOOT) as usize] = _arg0;
                        });
                        (unsafe {
                            let mut _arg0: fixed = std::mem::zeroed();
                            (unsafe {
                                CCINIClass::Get_Fixed_6(
                                    &raw const (*ini),
                                    &raw mut _arg0,
                                    (*_lands_91_get_mut())
                                        [(land) as usize],
                                    c"Track".as_ptr(),
                                    1,
                                )
                            });
                            (*gptr).Cost[(SpeedType_SPEED_TRACK) as usize] = _arg0;
                        });
                        (unsafe {
                            let mut _arg0: fixed = std::mem::zeroed();
                            (unsafe {
                                CCINIClass::Get_Fixed_6(
                                    &raw const (*ini),
                                    &raw mut _arg0,
                                    (*_lands_91_get_mut())
                                        [(land) as usize],
                                    c"Wheel".as_ptr(),
                                    1,
                                )
                            });
                            (*gptr).Cost[(SpeedType_SPEED_WHEEL) as usize] = _arg0;
                        });
                        (unsafe {
                            let mut _arg0: fixed = std::mem::zeroed();
                            fixed::construct_1(&raw mut _arg0, 1);
                            (*gptr).Cost[(SpeedType_SPEED_WINGED) as usize] = _arg0;
                        });
                        (unsafe {
                            let mut _arg0: fixed = std::mem::zeroed();
                            (unsafe {
                                CCINIClass::Get_Fixed_6(
                                    &raw const (*ini),
                                    &raw mut _arg0,
                                    (*_lands_91_get_mut())
                                        [(land) as usize],
                                    c"Float".as_ptr(),
                                    1,
                                )
                            });
                            (*gptr).Cost[(SpeedType_SPEED_FLOAT) as usize] = _arg0;
                        });
                        (*gptr).Build = (unsafe {
                            CCINIClass::Get_Bool(
                                &raw const (*ini),
                                (*_lands_91_get_mut())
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
pub unsafe fn Themes(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*THEMECONTROL_92_get_mut()),
            )
        }) {
            {
                let mut theme: ThemeType = ThemeType_THEME_FIRST;
                'loop_: while ((theme as i32) < (ThemeType_THEME_COUNT as i32)) {
                    'for_body: {
                        if (unsafe {
                            CCINIClass::Is_Present_2(
                                &raw const (*ini),
                                (*THEMECONTROL_92_get_mut()),
                                (unsafe {
                                    ThemeClass::Base_Name(
                                        &raw const (*Theme_55_get_mut()),
                                        theme,
                                    )
                                }),
                            )
                        }) {
                            let mut buffer: [c_char; 128] = [(0 as c_char); 128];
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
                                let _buffer: *mut c_char = buffer.as_mut_ptr();
                                let _size: i32 =
                                    (::std::mem::size_of::<[c_char; 128]>() as i32);
                                CCINIClass::Get_String(
                                    &raw const (*ini),
                                    (*THEMECONTROL_92_get_mut()),
                                    (unsafe {
                                        ThemeClass::Base_Name(
                                            &raw const (*Theme_55_get_mut()),
                                            theme,
                                        )
                                    }),
                                    c"".as_ptr(),
                                    _buffer,
                                    _size,
                                )
                            });
                            let mut token: *const c_char =
                                (unsafe { strtok_90(buffer.as_mut_ptr(), c",".as_ptr()) })
                                    .cast_const();
                            if !((token).is_null()) {
                                scen = (unsafe { cnc_atoi(token) });
                            }
                            token = (unsafe { strtok_90(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const();
                            if !((token).is_null()) {
                                owners = (unsafe { Owner_From_Name_80(token) });
                            }
                            (unsafe {
                                ThemeClass::Set_Theme_Data(
                                    &raw mut (*Theme_55_get_mut()),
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
pub unsafe fn IQ(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present_1(
                &raw const (*ini),
                (*IQCONTROL_93_get_mut()),
            )
        }) {
            (*this).MaxIQ = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"MaxIQLevels".as_ptr(),
                    (*this).MaxIQ,
                )
            });
            (*this).IQSuperWeapons = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"SuperWeapons".as_ptr(),
                    (*this).IQSuperWeapons,
                )
            });
            (*this).IQProduction = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"Production".as_ptr(),
                    (*this).IQProduction,
                )
            });
            (*this).IQGuardArea = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"GuardArea".as_ptr(),
                    (*this).IQGuardArea,
                )
            });
            (*this).IQRepairSell = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"RepairSell".as_ptr(),
                    (*this).IQRepairSell,
                )
            });
            (*this).IQCrush = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"AutoCrush".as_ptr(),
                    (*this).IQCrush,
                )
            });
            (*this).IQScatter = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"Scatter".as_ptr(),
                    (*this).IQScatter,
                )
            });
            (*this).IQContentScan = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"ContentScan".as_ptr(),
                    (*this).IQContentScan,
                )
            });
            (*this).IQAircraft = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"Aircraft".as_ptr(),
                    (*this).IQAircraft,
                )
            });
            (*this).IQHarvester = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"Harvester".as_ptr(),
                    (*this).IQHarvester,
                )
            });
            (*this).IQSellBack = (unsafe {
                CCINIClass::Get_Int(
                    &raw const (*ini),
                    (*IQCONTROL_93_get_mut()),
                    c"SellBack".as_ptr(),
                    (*this).IQSellBack,
                )
            });
            return (true);
        }
        return (false);
    }
pub unsafe fn Objects(this: *mut Self, ini: *mut CCINIClass) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    Warheads_Heap::Count(
                        &raw const (*Warheads_44_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        WarheadTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                Warheads_Heap::Ptr(
                                    &raw const (*Warheads_44_get_mut()),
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
                        &raw const (*BulletTypes_46_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        BulletTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                BulletTypes_Heap::Ptr(
                                    &raw const (*BulletTypes_46_get_mut()),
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
                        &raw const (*Weapons_45_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        WeaponTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                Weapons_Heap::Ptr(
                                    &raw const (*Weapons_45_get_mut()),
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
                        &raw const (*UnitTypes_47_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        UnitTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                UnitTypes_Heap::Ptr(
                                    &raw const (*UnitTypes_47_get_mut()),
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
                        &raw const (*InfantryTypes_48_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        InfantryTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                InfantryTypes_Heap::Ptr(
                                    &raw const (*InfantryTypes_48_get_mut()),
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
                        &raw const (*VesselTypes_49_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        VesselTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                VesselTypes_Heap::Ptr(
                                    &raw const (*VesselTypes_49_get_mut()),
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
                        &raw const (*AircraftTypes_50_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        AircraftTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                AircraftTypes_Heap::Ptr(
                                    &raw const (*AircraftTypes_50_get_mut()),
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
                        &raw const (*BuildingTypes_51_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        BuildingTypeClass::Read_INI(
                            &raw mut (*(unsafe {
                                BuildingTypes_Heap::Ptr(
                                    &raw const (*BuildingTypes_51_get_mut()),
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
                        (&mut (*MissionControl_54_get_mut())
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
pub unsafe fn Difficulty(this: *mut Self, ini: *mut CCINIClass) -> bool {
        return (true);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GENERAL_84_SyncCell<T>(T);
impl<T> std::ops::Deref for GENERAL_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GENERAL_84_SyncCell<T> {}
unsafe impl<T> Send for GENERAL_84_SyncCell<T> {}

unsafe fn __static_init_GENERAL_84() -> GENERAL_84_SyncCell<*const c_char> {
    GENERAL_84_SyncCell(unsafe {  c"General".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static GENERAL_84: std::sync::OnceLock<GENERAL_84_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GENERAL_84_get() -> &'static *const c_char {
    &GENERAL_84.get_or_init(|| unsafe { __static_init_GENERAL_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GENERAL_84_get_mut() -> &'static mut *const c_char {
    let cell = GENERAL_84.get_or_init(|| unsafe { __static_init_GENERAL_84() });
    &mut (*(cell as *const GENERAL_84_SyncCell<*const c_char> as *mut GENERAL_84_SyncCell<*const c_char>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPLAYER_85_SyncCell<T>(T);
impl<T> std::ops::Deref for MPLAYER_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPLAYER_85_SyncCell<T> {}
unsafe impl<T> Send for MPLAYER_85_SyncCell<T> {}

unsafe fn __static_init_MPLAYER_85() -> MPLAYER_85_SyncCell<*const c_char> {
    MPLAYER_85_SyncCell(unsafe {  c"MultiplayerDefaults".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static MPLAYER_85: std::sync::OnceLock<MPLAYER_85_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPLAYER_85_get() -> &'static *const c_char {
    &MPLAYER_85.get_or_init(|| unsafe { __static_init_MPLAYER_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPLAYER_85_get_mut() -> &'static mut *const c_char {
    let cell = MPLAYER_85.get_or_init(|| unsafe { __static_init_MPLAYER_85() });
    &mut (*(cell as *const MPLAYER_85_SyncCell<*const c_char> as *mut MPLAYER_85_SyncCell<*const c_char>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RECHARGE_86_SyncCell<T>(T);
impl<T> std::ops::Deref for RECHARGE_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RECHARGE_86_SyncCell<T> {}
unsafe impl<T> Send for RECHARGE_86_SyncCell<T> {}

unsafe fn __static_init_RECHARGE_86() -> RECHARGE_86_SyncCell<*const c_char> {
    RECHARGE_86_SyncCell(unsafe {  c"Recharge".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static RECHARGE_86: std::sync::OnceLock<RECHARGE_86_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RECHARGE_86_get() -> &'static *const c_char {
    &RECHARGE_86.get_or_init(|| unsafe { __static_init_RECHARGE_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RECHARGE_86_get_mut() -> &'static mut *const c_char {
    let cell = RECHARGE_86.get_or_init(|| unsafe { __static_init_RECHARGE_86() });
    &mut (*(cell as *const RECHARGE_86_SyncCell<*const c_char> as *mut RECHARGE_86_SyncCell<*const c_char>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MAXIMUMS_87_SyncCell<T>(T);
impl<T> std::ops::Deref for MAXIMUMS_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MAXIMUMS_87_SyncCell<T> {}
unsafe impl<T> Send for MAXIMUMS_87_SyncCell<T> {}

unsafe fn __static_init_MAXIMUMS_87() -> MAXIMUMS_87_SyncCell<*const c_char> {
    MAXIMUMS_87_SyncCell(unsafe {  c"Maximums".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static MAXIMUMS_87: std::sync::OnceLock<MAXIMUMS_87_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MAXIMUMS_87_get() -> &'static *const c_char {
    &MAXIMUMS_87.get_or_init(|| unsafe { __static_init_MAXIMUMS_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MAXIMUMS_87_get_mut() -> &'static mut *const c_char {
    let cell = MAXIMUMS_87.get_or_init(|| unsafe { __static_init_MAXIMUMS_87() });
    &mut (*(cell as *const MAXIMUMS_87_SyncCell<*const c_char> as *mut MAXIMUMS_87_SyncCell<*const c_char>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AI_88_SyncCell<T>(T);
impl<T> std::ops::Deref for AI_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AI_88_SyncCell<T> {}
unsafe impl<T> Send for AI_88_SyncCell<T> {}

unsafe fn __static_init_AI_88() -> AI_88_SyncCell<*const c_char> {
    AI_88_SyncCell(unsafe {  c"AI".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static AI_88: std::sync::OnceLock<AI_88_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AI_88_get() -> &'static *const c_char {
    &AI_88.get_or_init(|| unsafe { __static_init_AI_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AI_88_get_mut() -> &'static mut *const c_char {
    let cell = AI_88.get_or_init(|| unsafe { __static_init_AI_88() });
    &mut (*(cell as *const AI_88_SyncCell<*const c_char> as *mut AI_88_SyncCell<*const c_char>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct POWERUPS_89_SyncCell<T>(T);
impl<T> std::ops::Deref for POWERUPS_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for POWERUPS_89_SyncCell<T> {}
unsafe impl<T> Send for POWERUPS_89_SyncCell<T> {}

unsafe fn __static_init_POWERUPS_89() -> POWERUPS_89_SyncCell<*const c_char> {
    POWERUPS_89_SyncCell(unsafe {  c"Powerups".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static POWERUPS_89: std::sync::OnceLock<POWERUPS_89_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn POWERUPS_89_get() -> &'static *const c_char {
    &POWERUPS_89.get_or_init(|| unsafe { __static_init_POWERUPS_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn POWERUPS_89_get_mut() -> &'static mut *const c_char {
    let cell = POWERUPS_89.get_or_init(|| unsafe { __static_init_POWERUPS_89() });
    &mut (*(cell as *const POWERUPS_89_SyncCell<*const c_char> as *mut POWERUPS_89_SyncCell<*const c_char>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _lands_91_SyncCell<T>(T);
impl<T> std::ops::Deref for _lands_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _lands_91_SyncCell<T> {}
unsafe impl<T> Send for _lands_91_SyncCell<T> {}

unsafe fn __static_init__lands_91() -> _lands_91_SyncCell<[*const c_char; 9]> {
    _lands_91_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static _lands_91: std::sync::OnceLock<_lands_91_SyncCell<[*const c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _lands_91_get() -> &'static [*const c_char; 9] {
    &_lands_91.get_or_init(|| unsafe { __static_init__lands_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _lands_91_get_mut() -> &'static mut [*const c_char; 9] {
    let cell = _lands_91.get_or_init(|| unsafe { __static_init__lands_91() });
    &mut (*(cell as *const _lands_91_SyncCell<[*const c_char; 9]> as *mut _lands_91_SyncCell<[*const c_char; 9]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct THEMECONTROL_92_SyncCell<T>(T);
impl<T> std::ops::Deref for THEMECONTROL_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for THEMECONTROL_92_SyncCell<T> {}
unsafe impl<T> Send for THEMECONTROL_92_SyncCell<T> {}

unsafe fn __static_init_THEMECONTROL_92() -> THEMECONTROL_92_SyncCell<*const c_char> {
    THEMECONTROL_92_SyncCell(unsafe {  c"ThemeControl".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static THEMECONTROL_92: std::sync::OnceLock<THEMECONTROL_92_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn THEMECONTROL_92_get() -> &'static *const c_char {
    &THEMECONTROL_92.get_or_init(|| unsafe { __static_init_THEMECONTROL_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn THEMECONTROL_92_get_mut() -> &'static mut *const c_char {
    let cell = THEMECONTROL_92.get_or_init(|| unsafe { __static_init_THEMECONTROL_92() });
    &mut (*(cell as *const THEMECONTROL_92_SyncCell<*const c_char> as *mut THEMECONTROL_92_SyncCell<*const c_char>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IQCONTROL_93_SyncCell<T>(T);
impl<T> std::ops::Deref for IQCONTROL_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IQCONTROL_93_SyncCell<T> {}
unsafe impl<T> Send for IQCONTROL_93_SyncCell<T> {}

unsafe fn __static_init_IQCONTROL_93() -> IQCONTROL_93_SyncCell<*const c_char> {
    IQCONTROL_93_SyncCell(unsafe {  c"IQ".as_ptr()
    })
}

/// The static, initialised exactly once.
pub static IQCONTROL_93: std::sync::OnceLock<IQCONTROL_93_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IQCONTROL_93_get() -> &'static *const c_char {
    &IQCONTROL_93.get_or_init(|| unsafe { __static_init_IQCONTROL_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IQCONTROL_93_get_mut() -> &'static mut *const c_char {
    let cell = IQCONTROL_93.get_or_init(|| unsafe { __static_init_IQCONTROL_93() });
    &mut (*(cell as *const IQCONTROL_93_SyncCell<*const c_char> as *mut IQCONTROL_93_SyncCell<*const c_char>)).0
}

pub unsafe fn Is_MCV_Deploy_94() -> bool {
    return (if (*Special_57_get_mut()).UseMCVDeploy {
        ((*Special_57_get_mut()).IsMCVDeploy as i32)
    } else {
        ((*Rule_52_get_mut()).IsMCVDeploy as i32)
    } != 0);
}
pub unsafe fn __cpp2rust_init_globals() {
    PRECISION_0_get();
    _1_2_23_get();
    _1_3_24_get();
    _1_4_25_get();
    _3_4_26_get();
    _2_3_27_get();
    StubINI_62_get();
    StubINICount_63_get();
    StubRecord_43_get();
    Warheads_44_get();
    Weapons_45_get();
    BulletTypes_46_get();
    UnitTypes_47_get();
    InfantryTypes_48_get();
    VesselTypes_49_get();
    AircraftTypes_50_get();
    BuildingTypes_51_get();
    Ground_53_get();
    MissionControl_54_get();
    Theme_55_get();
    ChronalVortex_56_get();
    Special_57_get();
    Rule_52_get();
    CrateData_58_get();
    CrateNames_59_get();
    CrateShares_60_get();
    CrateAnims_61_get();
}
