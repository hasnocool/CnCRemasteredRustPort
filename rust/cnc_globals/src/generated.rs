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
pub type SpeedType = c_char;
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
pub type VoxType = c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub type DMonoType = u8;
pub const DMonoType_DMONO_OBJECT: DMonoType = 0;
pub const DMonoType_DMONO_HOUSE: DMonoType = 1;
pub const DMonoType_DMONO_STRESS: DMonoType = 2;
pub const DMonoType_DMONO_EVENTS: DMonoType = 3;
pub const DMonoType_DMONO_COUNT: DMonoType = 4;
pub const DMonoType_DMONO_FIRST: DMonoType = 0;
pub type TheaterType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct TeamFormDataStruct {
    pub TeamMaxSpeed: [MPHType; 10],
    pub TeamSpeed: [SpeedType; 10],
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct NewConfigType {
    pub DigitCard: u32,
    pub Port: u32,
    pub IRQ: u32,
    pub DMA: u32,
    pub BitsPerSample: u32,
    pub Channels: u32,
    pub Speed: u32,
    pub Reverse: bool,
    pub Language: [c_char; 4],
}
#[repr(C)]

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
impl MissionControlClass {
    pub unsafe fn construct_default(this: *mut Self) {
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
                let mut __v: MissionControlClass = std::mem::zeroed();
                MissionControlClass::construct_default(&raw mut __v);
                
                __v
            }
        }
    }
}
pub type anon_36 = u32;
pub const anon_36_MAX_VALUE: anon_36 = 255;
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Ptr: *mut c_void,
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut ptr: *mut c_void,
    ) {
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
        (&raw mut (*this).Ptr).write(ptr);
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GlobalPacketType {
    pub _stub: i32,
}
impl Default for GlobalPacketType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GlobalPacketType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemoteFileTransferType {
    pub _stub: i32,
}
impl Default for RemoteFileTransferType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemoteFileTransferType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CommHeaderType {
    pub _stub: i32,
}
impl Default for CommHeaderType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CommHeaderType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_37 = u32;
pub const anon_37_COMMAND_AND_CONQUER0: anon_37 = 43520;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IPXGlobalConnClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
pub struct AircraftClass {
    pub _stub: i32,
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimClass {
    pub _stub: i32,
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub _stub: i32,
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletClass {
    pub _stub: i32,
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FactoryClass {
    pub _stub: i32,
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub _stub: i32,
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryClass {
    pub _stub: i32,
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayClass {
    pub _stub: i32,
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeClass {
    pub _stub: i32,
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamClass {
    pub _stub: i32,
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub _stub: i32,
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateClass {
    pub _stub: i32,
}
impl Default for TemplateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainClass {
    pub _stub: i32,
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub _stub: i32,
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitClass {
    pub _stub: i32,
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VesselClass {
    pub _stub: i32,
}
impl Default for VesselClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerTypeClass {
    pub _stub: i32,
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub _stub: i32,
}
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
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub _stub: i32,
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
#[derive(Copy, Clone)]
pub struct AircraftTypeClass {
    pub _stub: i32,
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
pub struct InfantryTypeClass {
    pub _stub: i32,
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
pub struct BulletTypeClass {
    pub _stub: i32,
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
pub struct AnimTypeClass {
    pub _stub: i32,
}
impl Default for AnimTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitTypeClass {
    pub _stub: i32,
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
pub struct VesselTypeClass {
    pub _stub: i32,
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
pub struct TemplateTypeClass {
    pub _stub: i32,
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainTypeClass {
    pub _stub: i32,
}
impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayTypeClass {
    pub _stub: i32,
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeTypeClass {
    pub _stub: i32,
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub _stub: i32,
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub _stub: i32,
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WWMouseClass {
    pub _stub: i32,
}
impl Default for WWMouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WinTimerClass {
    pub _stub: i32,
}
impl Default for WinTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WinTimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PKey {
    pub _stub: i32,
}
impl Default for PKey {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PKey = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCINIClass {
    pub _stub: i32,
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RulesClass {
    pub _stub: i32,
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeyboardClass {
    pub _stub: i32,
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RandomClass {
    pub _stub: i32,
}
impl Default for RandomClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RandomClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RandomStraw {
    pub _stub: i32,
}
impl Default for RandomStraw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RandomStraw = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub _stub: i32,
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsClass {
    pub _stub: i32,
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LogicClass {
    pub _stub: i32,
}
impl Default for LogicClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ThemeClass {
    pub _stub: i32,
}
impl Default for ThemeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub _stub: i32,
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapEditClass {
    pub _stub: i32,
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapEditClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScoreClass {
    pub _stub: i32,
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CreditClass {
    pub _stub: i32,
}
impl Default for CreditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CreditClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub _stub: i32,
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MonoClass {
    pub _stub: i32,
}
impl Default for MonoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MonoClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BaseClass {
    pub _stub: i32,
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub _stub: i32,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SystemTimerClass {
    pub _stub: i32,
}
impl Default for SystemTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SystemTimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CarryoverClass {
    pub _stub: i32,
}
impl Default for CarryoverClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CarryoverClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Buffer {
    pub _stub: i32,
}
impl Default for Buffer {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Buffer = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MFCD {
    pub _stub: i32,
}
impl Default for MFCD {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MFCD = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SelectedObjectsType {
    pub _stub: i32,
}
impl Default for SelectedObjectsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_AircraftClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AircraftClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_AnimClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_AnimClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AnimClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_BuildingClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BuildingClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_BulletClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_BulletClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BulletClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_FactoryClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_FactoryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_FactoryClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_HouseClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_HouseClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_HouseClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_InfantryClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_InfantryClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_OverlayClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_OverlayClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_OverlayClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_SmudgeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_SmudgeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_SmudgeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TeamClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TeamClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TeamClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TeamTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TeamTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TeamTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TemplateClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TemplateClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TemplateClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TerrainClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TerrainClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TerrainClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TriggerClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TriggerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TriggerClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_UnitClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_UnitClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_UnitClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_VesselClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_VesselClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_VesselClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TriggerTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TriggerTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_HouseTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_HouseTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_HouseTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_BuildingTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_BuildingTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BuildingTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_AircraftTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_AircraftTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AircraftTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_InfantryTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_InfantryTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_InfantryTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_BulletTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_BulletTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BulletTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_AnimTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_AnimTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AnimTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_UnitTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_UnitTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_UnitTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_VesselTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_VesselTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_VesselTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TemplateTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TemplateTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TemplateTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TerrainTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TerrainTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TerrainTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_OverlayTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_OverlayTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_OverlayTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_SmudgeTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_SmudgeTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_SmudgeTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct QueueClass_EventClass__256_ {
    pub ActiveCount: i32,
}
impl Default for QueueClass_EventClass__256_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__256_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct QueueClass_EventClass__16384_ {
    pub ActiveCount: i32,
}
impl Default for QueueClass_EventClass__16384_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__16384_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub ActiveCount: i32,
}
impl Default for DynamicVectorClass_TriggerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub _stub: i32,
}
impl Default for CDTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TTimerClass_SystemTimerClass_ {
    pub _stub: i32,
}
impl TTimerClass_SystemTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this)._stub).write(value);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsVQ640_38_SyncCell<T>(T);
impl<T> std::ops::Deref for IsVQ640_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsVQ640_38_SyncCell<T> {}
unsafe impl<T> Send for IsVQ640_38_SyncCell<T> {}

unsafe fn __static_init_IsVQ640_38() -> IsVQ640_38_SyncCell<bool> {
    IsVQ640_38_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsVQ640_38: std::sync::OnceLock<IsVQ640_38_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsVQ640_38_get() -> &'static bool {
    &IsVQ640_38.get_or_init(|| unsafe { __static_init_IsVQ640_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsVQ640_38_get_mut() -> &'static mut bool {
    let cell = IsVQ640_38.get_or_init(|| unsafe { __static_init_IsVQ640_38() });
    &mut (*(cell as *const IsVQ640_38_SyncCell<bool> as *mut IsVQ640_38_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameVersion_39_SyncCell<T>(T);
impl<T> std::ops::Deref for GameVersion_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameVersion_39_SyncCell<T> {}
unsafe impl<T> Send for GameVersion_39_SyncCell<T> {}

unsafe fn __static_init_GameVersion_39() -> GameVersion_39_SyncCell<u64> {
    GameVersion_39_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static GameVersion_39: std::sync::OnceLock<GameVersion_39_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameVersion_39_get() -> &'static u64 {
    &GameVersion_39.get_or_init(|| unsafe { __static_init_GameVersion_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameVersion_39_get_mut() -> &'static mut u64 {
    let cell = GameVersion_39.get_or_init(|| unsafe { __static_init_GameVersion_39() });
    &mut (*(cell as *const GameVersion_39_SyncCell<u64> as *mut GameVersion_39_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_MotionCapture_40_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_MotionCapture_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_MotionCapture_40_SyncCell<T> {}
unsafe impl<T> Send for Debug_MotionCapture_40_SyncCell<T> {}

unsafe fn __static_init_Debug_MotionCapture_40() -> Debug_MotionCapture_40_SyncCell<bool> {
    Debug_MotionCapture_40_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_MotionCapture_40: std::sync::OnceLock<Debug_MotionCapture_40_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_MotionCapture_40_get() -> &'static bool {
    &Debug_MotionCapture_40.get_or_init(|| unsafe { __static_init_Debug_MotionCapture_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_MotionCapture_40_get_mut() -> &'static mut bool {
    let cell = Debug_MotionCapture_40.get_or_init(|| unsafe { __static_init_Debug_MotionCapture_40() });
    &mut (*(cell as *const Debug_MotionCapture_40_SyncCell<bool> as *mut Debug_MotionCapture_40_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Rotate_41_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Rotate_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Rotate_41_SyncCell<T> {}
unsafe impl<T> Send for Debug_Rotate_41_SyncCell<T> {}

unsafe fn __static_init_Debug_Rotate_41() -> Debug_Rotate_41_SyncCell<bool> {
    Debug_Rotate_41_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Rotate_41: std::sync::OnceLock<Debug_Rotate_41_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Rotate_41_get() -> &'static bool {
    &Debug_Rotate_41.get_or_init(|| unsafe { __static_init_Debug_Rotate_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Rotate_41_get_mut() -> &'static mut bool {
    let cell = Debug_Rotate_41.get_or_init(|| unsafe { __static_init_Debug_Rotate_41() });
    &mut (*(cell as *const Debug_Rotate_41_SyncCell<bool> as *mut Debug_Rotate_41_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Quiet_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Quiet_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Quiet_42_SyncCell<T> {}
unsafe impl<T> Send for Debug_Quiet_42_SyncCell<T> {}

unsafe fn __static_init_Debug_Quiet_42() -> Debug_Quiet_42_SyncCell<bool> {
    Debug_Quiet_42_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Quiet_42: std::sync::OnceLock<Debug_Quiet_42_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Quiet_42_get() -> &'static bool {
    &Debug_Quiet_42.get_or_init(|| unsafe { __static_init_Debug_Quiet_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Quiet_42_get_mut() -> &'static mut bool {
    let cell = Debug_Quiet_42.get_or_init(|| unsafe { __static_init_Debug_Quiet_42() });
    &mut (*(cell as *const Debug_Quiet_42_SyncCell<bool> as *mut Debug_Quiet_42_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Cheat_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Cheat_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Cheat_43_SyncCell<T> {}
unsafe impl<T> Send for Debug_Cheat_43_SyncCell<T> {}

unsafe fn __static_init_Debug_Cheat_43() -> Debug_Cheat_43_SyncCell<bool> {
    Debug_Cheat_43_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Cheat_43: std::sync::OnceLock<Debug_Cheat_43_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Cheat_43_get() -> &'static bool {
    &Debug_Cheat_43.get_or_init(|| unsafe { __static_init_Debug_Cheat_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Cheat_43_get_mut() -> &'static mut bool {
    let cell = Debug_Cheat_43.get_or_init(|| unsafe { __static_init_Debug_Cheat_43() });
    &mut (*(cell as *const Debug_Cheat_43_SyncCell<bool> as *mut Debug_Cheat_43_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Remap_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Remap_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Remap_44_SyncCell<T> {}
unsafe impl<T> Send for Debug_Remap_44_SyncCell<T> {}

unsafe fn __static_init_Debug_Remap_44() -> Debug_Remap_44_SyncCell<bool> {
    Debug_Remap_44_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Remap_44: std::sync::OnceLock<Debug_Remap_44_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Remap_44_get() -> &'static bool {
    &Debug_Remap_44.get_or_init(|| unsafe { __static_init_Debug_Remap_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Remap_44_get_mut() -> &'static mut bool {
    let cell = Debug_Remap_44.get_or_init(|| unsafe { __static_init_Debug_Remap_44() });
    &mut (*(cell as *const Debug_Remap_44_SyncCell<bool> as *mut Debug_Remap_44_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Icon_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Icon_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Icon_45_SyncCell<T> {}
unsafe impl<T> Send for Debug_Icon_45_SyncCell<T> {}

unsafe fn __static_init_Debug_Icon_45() -> Debug_Icon_45_SyncCell<bool> {
    Debug_Icon_45_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Icon_45: std::sync::OnceLock<Debug_Icon_45_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Icon_45_get() -> &'static bool {
    &Debug_Icon_45.get_or_init(|| unsafe { __static_init_Debug_Icon_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Icon_45_get_mut() -> &'static mut bool {
    let cell = Debug_Icon_45.get_or_init(|| unsafe { __static_init_Debug_Icon_45() });
    &mut (*(cell as *const Debug_Icon_45_SyncCell<bool> as *mut Debug_Icon_45_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Flag_46_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Flag_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Flag_46_SyncCell<T> {}
unsafe impl<T> Send for Debug_Flag_46_SyncCell<T> {}

unsafe fn __static_init_Debug_Flag_46() -> Debug_Flag_46_SyncCell<bool> {
    Debug_Flag_46_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Flag_46: std::sync::OnceLock<Debug_Flag_46_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_46_get() -> &'static bool {
    &Debug_Flag_46.get_or_init(|| unsafe { __static_init_Debug_Flag_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_46_get_mut() -> &'static mut bool {
    let cell = Debug_Flag_46.get_or_init(|| unsafe { __static_init_Debug_Flag_46() });
    &mut (*(cell as *const Debug_Flag_46_SyncCell<bool> as *mut Debug_Flag_46_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Lose_47_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Lose_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Lose_47_SyncCell<T> {}
unsafe impl<T> Send for Debug_Lose_47_SyncCell<T> {}

unsafe fn __static_init_Debug_Lose_47() -> Debug_Lose_47_SyncCell<bool> {
    Debug_Lose_47_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Lose_47: std::sync::OnceLock<Debug_Lose_47_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Lose_47_get() -> &'static bool {
    &Debug_Lose_47.get_or_init(|| unsafe { __static_init_Debug_Lose_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Lose_47_get_mut() -> &'static mut bool {
    let cell = Debug_Lose_47.get_or_init(|| unsafe { __static_init_Debug_Lose_47() });
    &mut (*(cell as *const Debug_Lose_47_SyncCell<bool> as *mut Debug_Lose_47_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Win_48_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Win_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Win_48_SyncCell<T> {}
unsafe impl<T> Send for Debug_Win_48_SyncCell<T> {}

unsafe fn __static_init_Debug_Win_48() -> Debug_Win_48_SyncCell<bool> {
    Debug_Win_48_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Win_48: std::sync::OnceLock<Debug_Win_48_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Win_48_get() -> &'static bool {
    &Debug_Win_48.get_or_init(|| unsafe { __static_init_Debug_Win_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Win_48_get_mut() -> &'static mut bool {
    let cell = Debug_Win_48.get_or_init(|| unsafe { __static_init_Debug_Win_48() });
    &mut (*(cell as *const Debug_Win_48_SyncCell<bool> as *mut Debug_Win_48_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_49_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_49_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_49() -> Debug_Map_49_SyncCell<bool> {
    Debug_Map_49_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_49: std::sync::OnceLock<Debug_Map_49_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_49_get() -> &'static bool {
    &Debug_Map_49.get_or_init(|| unsafe { __static_init_Debug_Map_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_49_get_mut() -> &'static mut bool {
    let cell = Debug_Map_49.get_or_init(|| unsafe { __static_init_Debug_Map_49() });
    &mut (*(cell as *const Debug_Map_49_SyncCell<bool> as *mut Debug_Map_49_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Passable_50_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Passable_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Passable_50_SyncCell<T> {}
unsafe impl<T> Send for Debug_Passable_50_SyncCell<T> {}

unsafe fn __static_init_Debug_Passable_50() -> Debug_Passable_50_SyncCell<bool> {
    Debug_Passable_50_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Passable_50: std::sync::OnceLock<Debug_Passable_50_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Passable_50_get() -> &'static bool {
    &Debug_Passable_50.get_or_init(|| unsafe { __static_init_Debug_Passable_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Passable_50_get_mut() -> &'static mut bool {
    let cell = Debug_Passable_50.get_or_init(|| unsafe { __static_init_Debug_Passable_50() });
    &mut (*(cell as *const Debug_Passable_50_SyncCell<bool> as *mut Debug_Passable_50_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Unshroud_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Unshroud_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Unshroud_51_SyncCell<T> {}
unsafe impl<T> Send for Debug_Unshroud_51_SyncCell<T> {}

unsafe fn __static_init_Debug_Unshroud_51() -> Debug_Unshroud_51_SyncCell<bool> {
    Debug_Unshroud_51_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Unshroud_51: std::sync::OnceLock<Debug_Unshroud_51_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_51_get() -> &'static bool {
    &Debug_Unshroud_51.get_or_init(|| unsafe { __static_init_Debug_Unshroud_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_51_get_mut() -> &'static mut bool {
    let cell = Debug_Unshroud_51.get_or_init(|| unsafe { __static_init_Debug_Unshroud_51() });
    &mut (*(cell as *const Debug_Unshroud_51_SyncCell<bool> as *mut Debug_Unshroud_51_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Threat_52_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Threat_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Threat_52_SyncCell<T> {}
unsafe impl<T> Send for Debug_Threat_52_SyncCell<T> {}

unsafe fn __static_init_Debug_Threat_52() -> Debug_Threat_52_SyncCell<bool> {
    Debug_Threat_52_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Threat_52: std::sync::OnceLock<Debug_Threat_52_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Threat_52_get() -> &'static bool {
    &Debug_Threat_52.get_or_init(|| unsafe { __static_init_Debug_Threat_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Threat_52_get_mut() -> &'static mut bool {
    let cell = Debug_Threat_52.get_or_init(|| unsafe { __static_init_Debug_Threat_52() });
    &mut (*(cell as *const Debug_Threat_52_SyncCell<bool> as *mut Debug_Threat_52_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Find_Path_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Find_Path_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Find_Path_53_SyncCell<T> {}
unsafe impl<T> Send for Debug_Find_Path_53_SyncCell<T> {}

unsafe fn __static_init_Debug_Find_Path_53() -> Debug_Find_Path_53_SyncCell<bool> {
    Debug_Find_Path_53_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Find_Path_53: std::sync::OnceLock<Debug_Find_Path_53_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Find_Path_53_get() -> &'static bool {
    &Debug_Find_Path_53.get_or_init(|| unsafe { __static_init_Debug_Find_Path_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Find_Path_53_get_mut() -> &'static mut bool {
    let cell = Debug_Find_Path_53.get_or_init(|| unsafe { __static_init_Debug_Find_Path_53() });
    &mut (*(cell as *const Debug_Find_Path_53_SyncCell<bool> as *mut Debug_Find_Path_53_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Check_Map_54_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Check_Map_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Check_Map_54_SyncCell<T> {}
unsafe impl<T> Send for Debug_Check_Map_54_SyncCell<T> {}

unsafe fn __static_init_Debug_Check_Map_54() -> Debug_Check_Map_54_SyncCell<bool> {
    Debug_Check_Map_54_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Check_Map_54: std::sync::OnceLock<Debug_Check_Map_54_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Check_Map_54_get() -> &'static bool {
    &Debug_Check_Map_54.get_or_init(|| unsafe { __static_init_Debug_Check_Map_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Check_Map_54_get_mut() -> &'static mut bool {
    let cell = Debug_Check_Map_54.get_or_init(|| unsafe { __static_init_Debug_Check_Map_54() });
    &mut (*(cell as *const Debug_Check_Map_54_SyncCell<bool> as *mut Debug_Check_Map_54_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Playtest_55_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Playtest_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Playtest_55_SyncCell<T> {}
unsafe impl<T> Send for Debug_Playtest_55_SyncCell<T> {}

unsafe fn __static_init_Debug_Playtest_55() -> Debug_Playtest_55_SyncCell<bool> {
    Debug_Playtest_55_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Playtest_55: std::sync::OnceLock<Debug_Playtest_55_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Playtest_55_get() -> &'static bool {
    &Debug_Playtest_55.get_or_init(|| unsafe { __static_init_Debug_Playtest_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Playtest_55_get_mut() -> &'static mut bool {
    let cell = Debug_Playtest_55.get_or_init(|| unsafe { __static_init_Debug_Playtest_55() });
    &mut (*(cell as *const Debug_Playtest_55_SyncCell<bool> as *mut Debug_Playtest_55_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Heap_Dump_56_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Heap_Dump_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Heap_Dump_56_SyncCell<T> {}
unsafe impl<T> Send for Debug_Heap_Dump_56_SyncCell<T> {}

unsafe fn __static_init_Debug_Heap_Dump_56() -> Debug_Heap_Dump_56_SyncCell<bool> {
    Debug_Heap_Dump_56_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Heap_Dump_56: std::sync::OnceLock<Debug_Heap_Dump_56_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Heap_Dump_56_get() -> &'static bool {
    &Debug_Heap_Dump_56.get_or_init(|| unsafe { __static_init_Debug_Heap_Dump_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Heap_Dump_56_get_mut() -> &'static mut bool {
    let cell = Debug_Heap_Dump_56.get_or_init(|| unsafe { __static_init_Debug_Heap_Dump_56() });
    &mut (*(cell as *const Debug_Heap_Dump_56_SyncCell<bool> as *mut Debug_Heap_Dump_56_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Smart_Print_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Smart_Print_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Smart_Print_57_SyncCell<T> {}
unsafe impl<T> Send for Debug_Smart_Print_57_SyncCell<T> {}

unsafe fn __static_init_Debug_Smart_Print_57() -> Debug_Smart_Print_57_SyncCell<bool> {
    Debug_Smart_Print_57_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Smart_Print_57: std::sync::OnceLock<Debug_Smart_Print_57_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Smart_Print_57_get() -> &'static bool {
    &Debug_Smart_Print_57.get_or_init(|| unsafe { __static_init_Debug_Smart_Print_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Smart_Print_57_get_mut() -> &'static mut bool {
    let cell = Debug_Smart_Print_57.get_or_init(|| unsafe { __static_init_Debug_Smart_Print_57() });
    &mut (*(cell as *const Debug_Smart_Print_57_SyncCell<bool> as *mut Debug_Smart_Print_57_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Trap_Check_Heap_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Trap_Check_Heap_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Trap_Check_Heap_58_SyncCell<T> {}
unsafe impl<T> Send for Debug_Trap_Check_Heap_58_SyncCell<T> {}

unsafe fn __static_init_Debug_Trap_Check_Heap_58() -> Debug_Trap_Check_Heap_58_SyncCell<bool> {
    Debug_Trap_Check_Heap_58_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Trap_Check_Heap_58: std::sync::OnceLock<Debug_Trap_Check_Heap_58_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Trap_Check_Heap_58_get() -> &'static bool {
    &Debug_Trap_Check_Heap_58.get_or_init(|| unsafe { __static_init_Debug_Trap_Check_Heap_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Trap_Check_Heap_58_get_mut() -> &'static mut bool {
    let cell = Debug_Trap_Check_Heap_58.get_or_init(|| unsafe { __static_init_Debug_Trap_Check_Heap_58() });
    &mut (*(cell as *const Debug_Trap_Check_Heap_58_SyncCell<bool> as *mut Debug_Trap_Check_Heap_58_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Modem_Dump_59_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Modem_Dump_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Modem_Dump_59_SyncCell<T> {}
unsafe impl<T> Send for Debug_Modem_Dump_59_SyncCell<T> {}

unsafe fn __static_init_Debug_Modem_Dump_59() -> Debug_Modem_Dump_59_SyncCell<bool> {
    Debug_Modem_Dump_59_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Modem_Dump_59: std::sync::OnceLock<Debug_Modem_Dump_59_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Modem_Dump_59_get() -> &'static bool {
    &Debug_Modem_Dump_59.get_or_init(|| unsafe { __static_init_Debug_Modem_Dump_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Modem_Dump_59_get_mut() -> &'static mut bool {
    let cell = Debug_Modem_Dump_59.get_or_init(|| unsafe { __static_init_Debug_Modem_Dump_59() });
    &mut (*(cell as *const Debug_Modem_Dump_59_SyncCell<bool> as *mut Debug_Modem_Dump_59_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Print_Events_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Print_Events_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Print_Events_60_SyncCell<T> {}
unsafe impl<T> Send for Debug_Print_Events_60_SyncCell<T> {}

unsafe fn __static_init_Debug_Print_Events_60() -> Debug_Print_Events_60_SyncCell<bool> {
    Debug_Print_Events_60_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Print_Events_60: std::sync::OnceLock<Debug_Print_Events_60_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Print_Events_60_get() -> &'static bool {
    &Debug_Print_Events_60.get_or_init(|| unsafe { __static_init_Debug_Print_Events_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Print_Events_60_get_mut() -> &'static mut bool {
    let cell = Debug_Print_Events_60.get_or_init(|| unsafe { __static_init_Debug_Print_Events_60() });
    &mut (*(cell as *const Debug_Print_Events_60_SyncCell<bool> as *mut Debug_Print_Events_60_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Force_Crash_61_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Force_Crash_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Force_Crash_61_SyncCell<T> {}
unsafe impl<T> Send for Debug_Force_Crash_61_SyncCell<T> {}

unsafe fn __static_init_Debug_Force_Crash_61() -> Debug_Force_Crash_61_SyncCell<bool> {
    Debug_Force_Crash_61_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Force_Crash_61: std::sync::OnceLock<Debug_Force_Crash_61_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Force_Crash_61_get() -> &'static bool {
    &Debug_Force_Crash_61.get_or_init(|| unsafe { __static_init_Debug_Force_Crash_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Force_Crash_61_get_mut() -> &'static mut bool {
    let cell = Debug_Force_Crash_61.get_or_init(|| unsafe { __static_init_Debug_Force_Crash_61() });
    &mut (*(cell as *const Debug_Force_Crash_61_SyncCell<bool> as *mut Debug_Force_Crash_61_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_62_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_62_SyncCell<T> {}

unsafe fn __static_init_Aircraft_62() -> Aircraft_62_SyncCell<TFixedIHeapClass_AircraftClass_> {
    Aircraft_62_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_AircraftClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Aircraft_62: std::sync::OnceLock<Aircraft_62_SyncCell<TFixedIHeapClass_AircraftClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_62_get() -> &'static TFixedIHeapClass_AircraftClass_ {
    &Aircraft_62.get_or_init(|| unsafe { __static_init_Aircraft_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_62_get_mut() -> &'static mut TFixedIHeapClass_AircraftClass_ {
    let cell = Aircraft_62.get_or_init(|| unsafe { __static_init_Aircraft_62() });
    &mut (*(cell as *const Aircraft_62_SyncCell<TFixedIHeapClass_AircraftClass_> as *mut Aircraft_62_SyncCell<TFixedIHeapClass_AircraftClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Anims_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Anims_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Anims_63_SyncCell<T> {}
unsafe impl<T> Send for Anims_63_SyncCell<T> {}

unsafe fn __static_init_Anims_63() -> Anims_63_SyncCell<TFixedIHeapClass_AnimClass_> {
    Anims_63_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_AnimClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Anims_63: std::sync::OnceLock<Anims_63_SyncCell<TFixedIHeapClass_AnimClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Anims_63_get() -> &'static TFixedIHeapClass_AnimClass_ {
    &Anims_63.get_or_init(|| unsafe { __static_init_Anims_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Anims_63_get_mut() -> &'static mut TFixedIHeapClass_AnimClass_ {
    let cell = Anims_63.get_or_init(|| unsafe { __static_init_Anims_63() });
    &mut (*(cell as *const Anims_63_SyncCell<TFixedIHeapClass_AnimClass_> as *mut Anims_63_SyncCell<TFixedIHeapClass_AnimClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_64_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_64_SyncCell<T> {}
unsafe impl<T> Send for Buildings_64_SyncCell<T> {}

unsafe fn __static_init_Buildings_64() -> Buildings_64_SyncCell<TFixedIHeapClass_BuildingClass_> {
    Buildings_64_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_BuildingClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Buildings_64: std::sync::OnceLock<Buildings_64_SyncCell<TFixedIHeapClass_BuildingClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_64_get() -> &'static TFixedIHeapClass_BuildingClass_ {
    &Buildings_64.get_or_init(|| unsafe { __static_init_Buildings_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_64_get_mut() -> &'static mut TFixedIHeapClass_BuildingClass_ {
    let cell = Buildings_64.get_or_init(|| unsafe { __static_init_Buildings_64() });
    &mut (*(cell as *const Buildings_64_SyncCell<TFixedIHeapClass_BuildingClass_> as *mut Buildings_64_SyncCell<TFixedIHeapClass_BuildingClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bullets_65_SyncCell<T>(T);
impl<T> std::ops::Deref for Bullets_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bullets_65_SyncCell<T> {}
unsafe impl<T> Send for Bullets_65_SyncCell<T> {}

unsafe fn __static_init_Bullets_65() -> Bullets_65_SyncCell<TFixedIHeapClass_BulletClass_> {
    Bullets_65_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_BulletClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bullets_65: std::sync::OnceLock<Bullets_65_SyncCell<TFixedIHeapClass_BulletClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bullets_65_get() -> &'static TFixedIHeapClass_BulletClass_ {
    &Bullets_65.get_or_init(|| unsafe { __static_init_Bullets_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bullets_65_get_mut() -> &'static mut TFixedIHeapClass_BulletClass_ {
    let cell = Bullets_65.get_or_init(|| unsafe { __static_init_Bullets_65() });
    &mut (*(cell as *const Bullets_65_SyncCell<TFixedIHeapClass_BulletClass_> as *mut Bullets_65_SyncCell<TFixedIHeapClass_BulletClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Factories_66_SyncCell<T>(T);
impl<T> std::ops::Deref for Factories_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Factories_66_SyncCell<T> {}
unsafe impl<T> Send for Factories_66_SyncCell<T> {}

unsafe fn __static_init_Factories_66() -> Factories_66_SyncCell<TFixedIHeapClass_FactoryClass_> {
    Factories_66_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_FactoryClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Factories_66: std::sync::OnceLock<Factories_66_SyncCell<TFixedIHeapClass_FactoryClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Factories_66_get() -> &'static TFixedIHeapClass_FactoryClass_ {
    &Factories_66.get_or_init(|| unsafe { __static_init_Factories_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Factories_66_get_mut() -> &'static mut TFixedIHeapClass_FactoryClass_ {
    let cell = Factories_66.get_or_init(|| unsafe { __static_init_Factories_66() });
    &mut (*(cell as *const Factories_66_SyncCell<TFixedIHeapClass_FactoryClass_> as *mut Factories_66_SyncCell<TFixedIHeapClass_FactoryClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Houses_67_SyncCell<T>(T);
impl<T> std::ops::Deref for Houses_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Houses_67_SyncCell<T> {}
unsafe impl<T> Send for Houses_67_SyncCell<T> {}

unsafe fn __static_init_Houses_67() -> Houses_67_SyncCell<TFixedIHeapClass_HouseClass_> {
    Houses_67_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_HouseClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Houses_67: std::sync::OnceLock<Houses_67_SyncCell<TFixedIHeapClass_HouseClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Houses_67_get() -> &'static TFixedIHeapClass_HouseClass_ {
    &Houses_67.get_or_init(|| unsafe { __static_init_Houses_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Houses_67_get_mut() -> &'static mut TFixedIHeapClass_HouseClass_ {
    let cell = Houses_67.get_or_init(|| unsafe { __static_init_Houses_67() });
    &mut (*(cell as *const Houses_67_SyncCell<TFixedIHeapClass_HouseClass_> as *mut Houses_67_SyncCell<TFixedIHeapClass_HouseClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_68_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_68_SyncCell<T> {}
unsafe impl<T> Send for Infantry_68_SyncCell<T> {}

unsafe fn __static_init_Infantry_68() -> Infantry_68_SyncCell<TFixedIHeapClass_InfantryClass_> {
    Infantry_68_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_InfantryClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Infantry_68: std::sync::OnceLock<Infantry_68_SyncCell<TFixedIHeapClass_InfantryClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_68_get() -> &'static TFixedIHeapClass_InfantryClass_ {
    &Infantry_68.get_or_init(|| unsafe { __static_init_Infantry_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_68_get_mut() -> &'static mut TFixedIHeapClass_InfantryClass_ {
    let cell = Infantry_68.get_or_init(|| unsafe { __static_init_Infantry_68() });
    &mut (*(cell as *const Infantry_68_SyncCell<TFixedIHeapClass_InfantryClass_> as *mut Infantry_68_SyncCell<TFixedIHeapClass_InfantryClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Overlays_69_SyncCell<T>(T);
impl<T> std::ops::Deref for Overlays_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Overlays_69_SyncCell<T> {}
unsafe impl<T> Send for Overlays_69_SyncCell<T> {}

unsafe fn __static_init_Overlays_69() -> Overlays_69_SyncCell<TFixedIHeapClass_OverlayClass_> {
    Overlays_69_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_OverlayClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Overlays_69: std::sync::OnceLock<Overlays_69_SyncCell<TFixedIHeapClass_OverlayClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Overlays_69_get() -> &'static TFixedIHeapClass_OverlayClass_ {
    &Overlays_69.get_or_init(|| unsafe { __static_init_Overlays_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Overlays_69_get_mut() -> &'static mut TFixedIHeapClass_OverlayClass_ {
    let cell = Overlays_69.get_or_init(|| unsafe { __static_init_Overlays_69() });
    &mut (*(cell as *const Overlays_69_SyncCell<TFixedIHeapClass_OverlayClass_> as *mut Overlays_69_SyncCell<TFixedIHeapClass_OverlayClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Smudges_70_SyncCell<T>(T);
impl<T> std::ops::Deref for Smudges_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Smudges_70_SyncCell<T> {}
unsafe impl<T> Send for Smudges_70_SyncCell<T> {}

unsafe fn __static_init_Smudges_70() -> Smudges_70_SyncCell<TFixedIHeapClass_SmudgeClass_> {
    Smudges_70_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_SmudgeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Smudges_70: std::sync::OnceLock<Smudges_70_SyncCell<TFixedIHeapClass_SmudgeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Smudges_70_get() -> &'static TFixedIHeapClass_SmudgeClass_ {
    &Smudges_70.get_or_init(|| unsafe { __static_init_Smudges_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Smudges_70_get_mut() -> &'static mut TFixedIHeapClass_SmudgeClass_ {
    let cell = Smudges_70.get_or_init(|| unsafe { __static_init_Smudges_70() });
    &mut (*(cell as *const Smudges_70_SyncCell<TFixedIHeapClass_SmudgeClass_> as *mut Smudges_70_SyncCell<TFixedIHeapClass_SmudgeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Teams_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Teams_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Teams_71_SyncCell<T> {}
unsafe impl<T> Send for Teams_71_SyncCell<T> {}

unsafe fn __static_init_Teams_71() -> Teams_71_SyncCell<TFixedIHeapClass_TeamClass_> {
    Teams_71_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TeamClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Teams_71: std::sync::OnceLock<Teams_71_SyncCell<TFixedIHeapClass_TeamClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Teams_71_get() -> &'static TFixedIHeapClass_TeamClass_ {
    &Teams_71.get_or_init(|| unsafe { __static_init_Teams_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Teams_71_get_mut() -> &'static mut TFixedIHeapClass_TeamClass_ {
    let cell = Teams_71.get_or_init(|| unsafe { __static_init_Teams_71() });
    &mut (*(cell as *const Teams_71_SyncCell<TFixedIHeapClass_TeamClass_> as *mut Teams_71_SyncCell<TFixedIHeapClass_TeamClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamTypes_72_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamTypes_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamTypes_72_SyncCell<T> {}
unsafe impl<T> Send for TeamTypes_72_SyncCell<T> {}

unsafe fn __static_init_TeamTypes_72() -> TeamTypes_72_SyncCell<TFixedIHeapClass_TeamTypeClass_> {
    TeamTypes_72_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TeamTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TeamTypes_72: std::sync::OnceLock<TeamTypes_72_SyncCell<TFixedIHeapClass_TeamTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_72_get() -> &'static TFixedIHeapClass_TeamTypeClass_ {
    &TeamTypes_72.get_or_init(|| unsafe { __static_init_TeamTypes_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_72_get_mut() -> &'static mut TFixedIHeapClass_TeamTypeClass_ {
    let cell = TeamTypes_72.get_or_init(|| unsafe { __static_init_TeamTypes_72() });
    &mut (*(cell as *const TeamTypes_72_SyncCell<TFixedIHeapClass_TeamTypeClass_> as *mut TeamTypes_72_SyncCell<TFixedIHeapClass_TeamTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Templates_73_SyncCell<T>(T);
impl<T> std::ops::Deref for Templates_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Templates_73_SyncCell<T> {}
unsafe impl<T> Send for Templates_73_SyncCell<T> {}

unsafe fn __static_init_Templates_73() -> Templates_73_SyncCell<TFixedIHeapClass_TemplateClass_> {
    Templates_73_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TemplateClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Templates_73: std::sync::OnceLock<Templates_73_SyncCell<TFixedIHeapClass_TemplateClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Templates_73_get() -> &'static TFixedIHeapClass_TemplateClass_ {
    &Templates_73.get_or_init(|| unsafe { __static_init_Templates_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Templates_73_get_mut() -> &'static mut TFixedIHeapClass_TemplateClass_ {
    let cell = Templates_73.get_or_init(|| unsafe { __static_init_Templates_73() });
    &mut (*(cell as *const Templates_73_SyncCell<TFixedIHeapClass_TemplateClass_> as *mut Templates_73_SyncCell<TFixedIHeapClass_TemplateClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Terrains_74_SyncCell<T>(T);
impl<T> std::ops::Deref for Terrains_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Terrains_74_SyncCell<T> {}
unsafe impl<T> Send for Terrains_74_SyncCell<T> {}

unsafe fn __static_init_Terrains_74() -> Terrains_74_SyncCell<TFixedIHeapClass_TerrainClass_> {
    Terrains_74_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TerrainClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Terrains_74: std::sync::OnceLock<Terrains_74_SyncCell<TFixedIHeapClass_TerrainClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Terrains_74_get() -> &'static TFixedIHeapClass_TerrainClass_ {
    &Terrains_74.get_or_init(|| unsafe { __static_init_Terrains_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Terrains_74_get_mut() -> &'static mut TFixedIHeapClass_TerrainClass_ {
    let cell = Terrains_74.get_or_init(|| unsafe { __static_init_Terrains_74() });
    &mut (*(cell as *const Terrains_74_SyncCell<TFixedIHeapClass_TerrainClass_> as *mut Terrains_74_SyncCell<TFixedIHeapClass_TerrainClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Triggers_75_SyncCell<T>(T);
impl<T> std::ops::Deref for Triggers_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Triggers_75_SyncCell<T> {}
unsafe impl<T> Send for Triggers_75_SyncCell<T> {}

unsafe fn __static_init_Triggers_75() -> Triggers_75_SyncCell<TFixedIHeapClass_TriggerClass_> {
    Triggers_75_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TriggerClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Triggers_75: std::sync::OnceLock<Triggers_75_SyncCell<TFixedIHeapClass_TriggerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Triggers_75_get() -> &'static TFixedIHeapClass_TriggerClass_ {
    &Triggers_75.get_or_init(|| unsafe { __static_init_Triggers_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Triggers_75_get_mut() -> &'static mut TFixedIHeapClass_TriggerClass_ {
    let cell = Triggers_75.get_or_init(|| unsafe { __static_init_Triggers_75() });
    &mut (*(cell as *const Triggers_75_SyncCell<TFixedIHeapClass_TriggerClass_> as *mut Triggers_75_SyncCell<TFixedIHeapClass_TriggerClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_76_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_76_SyncCell<T> {}
unsafe impl<T> Send for Units_76_SyncCell<T> {}

unsafe fn __static_init_Units_76() -> Units_76_SyncCell<TFixedIHeapClass_UnitClass_> {
    Units_76_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_UnitClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Units_76: std::sync::OnceLock<Units_76_SyncCell<TFixedIHeapClass_UnitClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_76_get() -> &'static TFixedIHeapClass_UnitClass_ {
    &Units_76.get_or_init(|| unsafe { __static_init_Units_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_76_get_mut() -> &'static mut TFixedIHeapClass_UnitClass_ {
    let cell = Units_76.get_or_init(|| unsafe { __static_init_Units_76() });
    &mut (*(cell as *const Units_76_SyncCell<TFixedIHeapClass_UnitClass_> as *mut Units_76_SyncCell<TFixedIHeapClass_UnitClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Vessels_77_SyncCell<T>(T);
impl<T> std::ops::Deref for Vessels_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Vessels_77_SyncCell<T> {}
unsafe impl<T> Send for Vessels_77_SyncCell<T> {}

unsafe fn __static_init_Vessels_77() -> Vessels_77_SyncCell<TFixedIHeapClass_VesselClass_> {
    Vessels_77_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_VesselClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Vessels_77: std::sync::OnceLock<Vessels_77_SyncCell<TFixedIHeapClass_VesselClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Vessels_77_get() -> &'static TFixedIHeapClass_VesselClass_ {
    &Vessels_77.get_or_init(|| unsafe { __static_init_Vessels_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Vessels_77_get_mut() -> &'static mut TFixedIHeapClass_VesselClass_ {
    let cell = Vessels_77.get_or_init(|| unsafe { __static_init_Vessels_77() });
    &mut (*(cell as *const Vessels_77_SyncCell<TFixedIHeapClass_VesselClass_> as *mut Vessels_77_SyncCell<TFixedIHeapClass_VesselClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTypes_78_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTypes_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTypes_78_SyncCell<T> {}
unsafe impl<T> Send for TriggerTypes_78_SyncCell<T> {}

unsafe fn __static_init_TriggerTypes_78() -> TriggerTypes_78_SyncCell<TFixedIHeapClass_TriggerTypeClass_> {
    TriggerTypes_78_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TriggerTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TriggerTypes_78: std::sync::OnceLock<TriggerTypes_78_SyncCell<TFixedIHeapClass_TriggerTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_78_get() -> &'static TFixedIHeapClass_TriggerTypeClass_ {
    &TriggerTypes_78.get_or_init(|| unsafe { __static_init_TriggerTypes_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_78_get_mut() -> &'static mut TFixedIHeapClass_TriggerTypeClass_ {
    let cell = TriggerTypes_78.get_or_init(|| unsafe { __static_init_TriggerTypes_78() });
    &mut (*(cell as *const TriggerTypes_78_SyncCell<TFixedIHeapClass_TriggerTypeClass_> as *mut TriggerTypes_78_SyncCell<TFixedIHeapClass_TriggerTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypes_79_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypes_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypes_79_SyncCell<T> {}
unsafe impl<T> Send for HouseTypes_79_SyncCell<T> {}

unsafe fn __static_init_HouseTypes_79() -> HouseTypes_79_SyncCell<TFixedIHeapClass_HouseTypeClass_> {
    HouseTypes_79_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_HouseTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HouseTypes_79: std::sync::OnceLock<HouseTypes_79_SyncCell<TFixedIHeapClass_HouseTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypes_79_get() -> &'static TFixedIHeapClass_HouseTypeClass_ {
    &HouseTypes_79.get_or_init(|| unsafe { __static_init_HouseTypes_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypes_79_get_mut() -> &'static mut TFixedIHeapClass_HouseTypeClass_ {
    let cell = HouseTypes_79.get_or_init(|| unsafe { __static_init_HouseTypes_79() });
    &mut (*(cell as *const HouseTypes_79_SyncCell<TFixedIHeapClass_HouseTypeClass_> as *mut HouseTypes_79_SyncCell<TFixedIHeapClass_HouseTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildingTypes_80_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildingTypes_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildingTypes_80_SyncCell<T> {}
unsafe impl<T> Send for BuildingTypes_80_SyncCell<T> {}

unsafe fn __static_init_BuildingTypes_80() -> BuildingTypes_80_SyncCell<TFixedIHeapClass_BuildingTypeClass_> {
    BuildingTypes_80_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_BuildingTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BuildingTypes_80: std::sync::OnceLock<BuildingTypes_80_SyncCell<TFixedIHeapClass_BuildingTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypes_80_get() -> &'static TFixedIHeapClass_BuildingTypeClass_ {
    &BuildingTypes_80.get_or_init(|| unsafe { __static_init_BuildingTypes_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildingTypes_80_get_mut() -> &'static mut TFixedIHeapClass_BuildingTypeClass_ {
    let cell = BuildingTypes_80.get_or_init(|| unsafe { __static_init_BuildingTypes_80() });
    &mut (*(cell as *const BuildingTypes_80_SyncCell<TFixedIHeapClass_BuildingTypeClass_> as *mut BuildingTypes_80_SyncCell<TFixedIHeapClass_BuildingTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AircraftTypes_81_SyncCell<T>(T);
impl<T> std::ops::Deref for AircraftTypes_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AircraftTypes_81_SyncCell<T> {}
unsafe impl<T> Send for AircraftTypes_81_SyncCell<T> {}

unsafe fn __static_init_AircraftTypes_81() -> AircraftTypes_81_SyncCell<TFixedIHeapClass_AircraftTypeClass_> {
    AircraftTypes_81_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_AircraftTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AircraftTypes_81: std::sync::OnceLock<AircraftTypes_81_SyncCell<TFixedIHeapClass_AircraftTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypes_81_get() -> &'static TFixedIHeapClass_AircraftTypeClass_ {
    &AircraftTypes_81.get_or_init(|| unsafe { __static_init_AircraftTypes_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypes_81_get_mut() -> &'static mut TFixedIHeapClass_AircraftTypeClass_ {
    let cell = AircraftTypes_81.get_or_init(|| unsafe { __static_init_AircraftTypes_81() });
    &mut (*(cell as *const AircraftTypes_81_SyncCell<TFixedIHeapClass_AircraftTypeClass_> as *mut AircraftTypes_81_SyncCell<TFixedIHeapClass_AircraftTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InfantryTypes_82_SyncCell<T>(T);
impl<T> std::ops::Deref for InfantryTypes_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InfantryTypes_82_SyncCell<T> {}
unsafe impl<T> Send for InfantryTypes_82_SyncCell<T> {}

unsafe fn __static_init_InfantryTypes_82() -> InfantryTypes_82_SyncCell<TFixedIHeapClass_InfantryTypeClass_> {
    InfantryTypes_82_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_InfantryTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static InfantryTypes_82: std::sync::OnceLock<InfantryTypes_82_SyncCell<TFixedIHeapClass_InfantryTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_82_get() -> &'static TFixedIHeapClass_InfantryTypeClass_ {
    &InfantryTypes_82.get_or_init(|| unsafe { __static_init_InfantryTypes_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_82_get_mut() -> &'static mut TFixedIHeapClass_InfantryTypeClass_ {
    let cell = InfantryTypes_82.get_or_init(|| unsafe { __static_init_InfantryTypes_82() });
    &mut (*(cell as *const InfantryTypes_82_SyncCell<TFixedIHeapClass_InfantryTypeClass_> as *mut InfantryTypes_82_SyncCell<TFixedIHeapClass_InfantryTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BulletTypes_83_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletTypes_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletTypes_83_SyncCell<T> {}
unsafe impl<T> Send for BulletTypes_83_SyncCell<T> {}

unsafe fn __static_init_BulletTypes_83() -> BulletTypes_83_SyncCell<TFixedIHeapClass_BulletTypeClass_> {
    BulletTypes_83_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_BulletTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BulletTypes_83: std::sync::OnceLock<BulletTypes_83_SyncCell<TFixedIHeapClass_BulletTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletTypes_83_get() -> &'static TFixedIHeapClass_BulletTypeClass_ {
    &BulletTypes_83.get_or_init(|| unsafe { __static_init_BulletTypes_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletTypes_83_get_mut() -> &'static mut TFixedIHeapClass_BulletTypeClass_ {
    let cell = BulletTypes_83.get_or_init(|| unsafe { __static_init_BulletTypes_83() });
    &mut (*(cell as *const BulletTypes_83_SyncCell<TFixedIHeapClass_BulletTypeClass_> as *mut BulletTypes_83_SyncCell<TFixedIHeapClass_BulletTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimTypes_84_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimTypes_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimTypes_84_SyncCell<T> {}
unsafe impl<T> Send for AnimTypes_84_SyncCell<T> {}

unsafe fn __static_init_AnimTypes_84() -> AnimTypes_84_SyncCell<TFixedIHeapClass_AnimTypeClass_> {
    AnimTypes_84_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_AnimTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AnimTypes_84: std::sync::OnceLock<AnimTypes_84_SyncCell<TFixedIHeapClass_AnimTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimTypes_84_get() -> &'static TFixedIHeapClass_AnimTypeClass_ {
    &AnimTypes_84.get_or_init(|| unsafe { __static_init_AnimTypes_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimTypes_84_get_mut() -> &'static mut TFixedIHeapClass_AnimTypeClass_ {
    let cell = AnimTypes_84.get_or_init(|| unsafe { __static_init_AnimTypes_84() });
    &mut (*(cell as *const AnimTypes_84_SyncCell<TFixedIHeapClass_AnimTypeClass_> as *mut AnimTypes_84_SyncCell<TFixedIHeapClass_AnimTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitTypes_85_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitTypes_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitTypes_85_SyncCell<T> {}
unsafe impl<T> Send for UnitTypes_85_SyncCell<T> {}

unsafe fn __static_init_UnitTypes_85() -> UnitTypes_85_SyncCell<TFixedIHeapClass_UnitTypeClass_> {
    UnitTypes_85_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_UnitTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitTypes_85: std::sync::OnceLock<UnitTypes_85_SyncCell<TFixedIHeapClass_UnitTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitTypes_85_get() -> &'static TFixedIHeapClass_UnitTypeClass_ {
    &UnitTypes_85.get_or_init(|| unsafe { __static_init_UnitTypes_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitTypes_85_get_mut() -> &'static mut TFixedIHeapClass_UnitTypeClass_ {
    let cell = UnitTypes_85.get_or_init(|| unsafe { __static_init_UnitTypes_85() });
    &mut (*(cell as *const UnitTypes_85_SyncCell<TFixedIHeapClass_UnitTypeClass_> as *mut UnitTypes_85_SyncCell<TFixedIHeapClass_UnitTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VesselTypes_86_SyncCell<T>(T);
impl<T> std::ops::Deref for VesselTypes_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VesselTypes_86_SyncCell<T> {}
unsafe impl<T> Send for VesselTypes_86_SyncCell<T> {}

unsafe fn __static_init_VesselTypes_86() -> VesselTypes_86_SyncCell<TFixedIHeapClass_VesselTypeClass_> {
    VesselTypes_86_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_VesselTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VesselTypes_86: std::sync::OnceLock<VesselTypes_86_SyncCell<TFixedIHeapClass_VesselTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VesselTypes_86_get() -> &'static TFixedIHeapClass_VesselTypeClass_ {
    &VesselTypes_86.get_or_init(|| unsafe { __static_init_VesselTypes_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VesselTypes_86_get_mut() -> &'static mut TFixedIHeapClass_VesselTypeClass_ {
    let cell = VesselTypes_86.get_or_init(|| unsafe { __static_init_VesselTypes_86() });
    &mut (*(cell as *const VesselTypes_86_SyncCell<TFixedIHeapClass_VesselTypeClass_> as *mut VesselTypes_86_SyncCell<TFixedIHeapClass_VesselTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateTypes_87_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateTypes_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateTypes_87_SyncCell<T> {}
unsafe impl<T> Send for TemplateTypes_87_SyncCell<T> {}

unsafe fn __static_init_TemplateTypes_87() -> TemplateTypes_87_SyncCell<TFixedIHeapClass_TemplateTypeClass_> {
    TemplateTypes_87_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TemplateTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TemplateTypes_87: std::sync::OnceLock<TemplateTypes_87_SyncCell<TFixedIHeapClass_TemplateTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypes_87_get() -> &'static TFixedIHeapClass_TemplateTypeClass_ {
    &TemplateTypes_87.get_or_init(|| unsafe { __static_init_TemplateTypes_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateTypes_87_get_mut() -> &'static mut TFixedIHeapClass_TemplateTypeClass_ {
    let cell = TemplateTypes_87.get_or_init(|| unsafe { __static_init_TemplateTypes_87() });
    &mut (*(cell as *const TemplateTypes_87_SyncCell<TFixedIHeapClass_TemplateTypeClass_> as *mut TemplateTypes_87_SyncCell<TFixedIHeapClass_TemplateTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TerrainTypes_88_SyncCell<T>(T);
impl<T> std::ops::Deref for TerrainTypes_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TerrainTypes_88_SyncCell<T> {}
unsafe impl<T> Send for TerrainTypes_88_SyncCell<T> {}

unsafe fn __static_init_TerrainTypes_88() -> TerrainTypes_88_SyncCell<TFixedIHeapClass_TerrainTypeClass_> {
    TerrainTypes_88_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TerrainTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TerrainTypes_88: std::sync::OnceLock<TerrainTypes_88_SyncCell<TFixedIHeapClass_TerrainTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypes_88_get() -> &'static TFixedIHeapClass_TerrainTypeClass_ {
    &TerrainTypes_88.get_or_init(|| unsafe { __static_init_TerrainTypes_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypes_88_get_mut() -> &'static mut TFixedIHeapClass_TerrainTypeClass_ {
    let cell = TerrainTypes_88.get_or_init(|| unsafe { __static_init_TerrainTypes_88() });
    &mut (*(cell as *const TerrainTypes_88_SyncCell<TFixedIHeapClass_TerrainTypeClass_> as *mut TerrainTypes_88_SyncCell<TFixedIHeapClass_TerrainTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayTypes_89_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayTypes_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayTypes_89_SyncCell<T> {}
unsafe impl<T> Send for OverlayTypes_89_SyncCell<T> {}

unsafe fn __static_init_OverlayTypes_89() -> OverlayTypes_89_SyncCell<TFixedIHeapClass_OverlayTypeClass_> {
    OverlayTypes_89_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_OverlayTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OverlayTypes_89: std::sync::OnceLock<OverlayTypes_89_SyncCell<TFixedIHeapClass_OverlayTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypes_89_get() -> &'static TFixedIHeapClass_OverlayTypeClass_ {
    &OverlayTypes_89.get_or_init(|| unsafe { __static_init_OverlayTypes_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypes_89_get_mut() -> &'static mut TFixedIHeapClass_OverlayTypeClass_ {
    let cell = OverlayTypes_89.get_or_init(|| unsafe { __static_init_OverlayTypes_89() });
    &mut (*(cell as *const OverlayTypes_89_SyncCell<TFixedIHeapClass_OverlayTypeClass_> as *mut OverlayTypes_89_SyncCell<TFixedIHeapClass_OverlayTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeTypes_90_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeTypes_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeTypes_90_SyncCell<T> {}
unsafe impl<T> Send for SmudgeTypes_90_SyncCell<T> {}

unsafe fn __static_init_SmudgeTypes_90() -> SmudgeTypes_90_SyncCell<TFixedIHeapClass_SmudgeTypeClass_> {
    SmudgeTypes_90_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_SmudgeTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SmudgeTypes_90: std::sync::OnceLock<SmudgeTypes_90_SyncCell<TFixedIHeapClass_SmudgeTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypes_90_get() -> &'static TFixedIHeapClass_SmudgeTypeClass_ {
    &SmudgeTypes_90.get_or_init(|| unsafe { __static_init_SmudgeTypes_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypes_90_get_mut() -> &'static mut TFixedIHeapClass_SmudgeTypeClass_ {
    let cell = SmudgeTypes_90.get_or_init(|| unsafe { __static_init_SmudgeTypes_90() });
    &mut (*(cell as *const SmudgeTypes_90_SyncCell<TFixedIHeapClass_SmudgeTypeClass_> as *mut SmudgeTypes_90_SyncCell<TFixedIHeapClass_SmudgeTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamFormData_91_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamFormData_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamFormData_91_SyncCell<T> {}
unsafe impl<T> Send for TeamFormData_91_SyncCell<T> {}

unsafe fn __static_init_TeamFormData_91() -> TeamFormData_91_SyncCell<[TeamFormDataStruct; 20]> {
    TeamFormData_91_SyncCell(unsafe {  [<TeamFormDataStruct>::default(); 20] 
    })
}

/// The static, initialised exactly once.
pub static TeamFormData_91: std::sync::OnceLock<TeamFormData_91_SyncCell<[TeamFormDataStruct; 20]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamFormData_91_get() -> &'static [TeamFormDataStruct; 20] {
    &TeamFormData_91.get_or_init(|| unsafe { __static_init_TeamFormData_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamFormData_91_get_mut() -> &'static mut [TeamFormDataStruct; 20] {
    let cell = TeamFormData_91.get_or_init(|| unsafe { __static_init_TeamFormData_91() });
    &mut (*(cell as *const TeamFormData_91_SyncCell<[TeamFormDataStruct; 20]> as *mut TeamFormData_91_SyncCell<[TeamFormDataStruct; 20]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormMove_92_SyncCell<T>(T);
impl<T> std::ops::Deref for FormMove_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FormMove_92_SyncCell<T> {}
unsafe impl<T> Send for FormMove_92_SyncCell<T> {}

unsafe fn __static_init_FormMove_92() -> FormMove_92_SyncCell<bool> {
    FormMove_92_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static FormMove_92: std::sync::OnceLock<FormMove_92_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormMove_92_get() -> &'static bool {
    &FormMove_92.get_or_init(|| unsafe { __static_init_FormMove_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormMove_92_get_mut() -> &'static mut bool {
    let cell = FormMove_92.get_or_init(|| unsafe { __static_init_FormMove_92() });
    &mut (*(cell as *const FormMove_92_SyncCell<bool> as *mut FormMove_92_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormSpeed_93_SyncCell<T>(T);
impl<T> std::ops::Deref for FormSpeed_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FormSpeed_93_SyncCell<T> {}
unsafe impl<T> Send for FormSpeed_93_SyncCell<T> {}

unsafe fn __static_init_FormSpeed_93() -> FormSpeed_93_SyncCell<SpeedType> {
    FormSpeed_93_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static FormSpeed_93: std::sync::OnceLock<FormSpeed_93_SyncCell<SpeedType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormSpeed_93_get() -> &'static SpeedType {
    &FormSpeed_93.get_or_init(|| unsafe { __static_init_FormSpeed_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormSpeed_93_get_mut() -> &'static mut SpeedType {
    let cell = FormSpeed_93.get_or_init(|| unsafe { __static_init_FormSpeed_93() });
    &mut (*(cell as *const FormSpeed_93_SyncCell<SpeedType> as *mut FormSpeed_93_SyncCell<SpeedType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FormMaxSpeed_94_SyncCell<T>(T);
impl<T> std::ops::Deref for FormMaxSpeed_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FormMaxSpeed_94_SyncCell<T> {}
unsafe impl<T> Send for FormMaxSpeed_94_SyncCell<T> {}

unsafe fn __static_init_FormMaxSpeed_94() -> FormMaxSpeed_94_SyncCell<MPHType> {
    FormMaxSpeed_94_SyncCell(unsafe {  0_u8 
    })
}

/// The static, initialised exactly once.
pub static FormMaxSpeed_94: std::sync::OnceLock<FormMaxSpeed_94_SyncCell<MPHType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FormMaxSpeed_94_get() -> &'static MPHType {
    &FormMaxSpeed_94.get_or_init(|| unsafe { __static_init_FormMaxSpeed_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FormMaxSpeed_94_get_mut() -> &'static mut MPHType {
    let cell = FormMaxSpeed_94.get_or_init(|| unsafe { __static_init_FormMaxSpeed_94() });
    &mut (*(cell as *const FormMaxSpeed_94_SyncCell<MPHType> as *mut FormMaxSpeed_94_SyncCell<MPHType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _staging_buffer_95_SyncCell<T>(T);
impl<T> std::ops::Deref for _staging_buffer_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _staging_buffer_95_SyncCell<T> {}
unsafe impl<T> Send for _staging_buffer_95_SyncCell<T> {}

unsafe fn __static_init__staging_buffer_95() -> _staging_buffer_95_SyncCell<[c_char; 32000]> {
    _staging_buffer_95_SyncCell(unsafe {  [(0 as c_char); 32000] 
    })
}

/// The static, initialised exactly once.
pub static _staging_buffer_95: std::sync::OnceLock<_staging_buffer_95_SyncCell<[c_char; 32000]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _staging_buffer_95_get() -> &'static [c_char; 32000] {
    &_staging_buffer_95.get_or_init(|| unsafe { __static_init__staging_buffer_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _staging_buffer_95_get_mut() -> &'static mut [c_char; 32000] {
    let cell = _staging_buffer_95.get_or_init(|| unsafe { __static_init__staging_buffer_95() });
    &mut (*(cell as *const _staging_buffer_95_SyncCell<[c_char; 32000]> as *mut _staging_buffer_95_SyncCell<[c_char; 32000]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTanyaDead_96_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTanyaDead_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTanyaDead_96_SyncCell<T> {}
unsafe impl<T> Send for IsTanyaDead_96_SyncCell<T> {}

unsafe fn __static_init_IsTanyaDead_96() -> IsTanyaDead_96_SyncCell<bool> {
    IsTanyaDead_96_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTanyaDead_96: std::sync::OnceLock<IsTanyaDead_96_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTanyaDead_96_get() -> &'static bool {
    &IsTanyaDead_96.get_or_init(|| unsafe { __static_init_IsTanyaDead_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTanyaDead_96_get_mut() -> &'static mut bool {
    let cell = IsTanyaDead_96.get_or_init(|| unsafe { __static_init_IsTanyaDead_96() });
    &mut (*(cell as *const IsTanyaDead_96_SyncCell<bool> as *mut IsTanyaDead_96_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SaveTanya_97_SyncCell<T>(T);
impl<T> std::ops::Deref for SaveTanya_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SaveTanya_97_SyncCell<T> {}
unsafe impl<T> Send for SaveTanya_97_SyncCell<T> {}

unsafe fn __static_init_SaveTanya_97() -> SaveTanya_97_SyncCell<bool> {
    SaveTanya_97_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SaveTanya_97: std::sync::OnceLock<SaveTanya_97_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SaveTanya_97_get() -> &'static bool {
    &SaveTanya_97.get_or_init(|| unsafe { __static_init_SaveTanya_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SaveTanya_97_get_mut() -> &'static mut bool {
    let cell = SaveTanya_97.get_or_init(|| unsafe { __static_init_SaveTanya_97() });
    &mut (*(cell as *const SaveTanya_97_SyncCell<bool> as *mut SaveTanya_97_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AntsEnabled_98_SyncCell<T>(T);
impl<T> std::ops::Deref for AntsEnabled_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AntsEnabled_98_SyncCell<T> {}
unsafe impl<T> Send for AntsEnabled_98_SyncCell<T> {}

unsafe fn __static_init_AntsEnabled_98() -> AntsEnabled_98_SyncCell<bool> {
    AntsEnabled_98_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static AntsEnabled_98: std::sync::OnceLock<AntsEnabled_98_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AntsEnabled_98_get() -> &'static bool {
    &AntsEnabled_98.get_or_init(|| unsafe { __static_init_AntsEnabled_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AntsEnabled_98_get_mut() -> &'static mut bool {
    let cell = AntsEnabled_98.get_or_init(|| unsafe { __static_init_AntsEnabled_98() });
    &mut (*(cell as *const AntsEnabled_98_SyncCell<bool> as *mut AntsEnabled_98_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewUnitsEnabled_99_SyncCell<T>(T);
impl<T> std::ops::Deref for NewUnitsEnabled_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewUnitsEnabled_99_SyncCell<T> {}
unsafe impl<T> Send for NewUnitsEnabled_99_SyncCell<T> {}

unsafe fn __static_init_NewUnitsEnabled_99() -> NewUnitsEnabled_99_SyncCell<bool> {
    NewUnitsEnabled_99_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static NewUnitsEnabled_99: std::sync::OnceLock<NewUnitsEnabled_99_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewUnitsEnabled_99_get() -> &'static bool {
    &NewUnitsEnabled_99.get_or_init(|| unsafe { __static_init_NewUnitsEnabled_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewUnitsEnabled_99_get_mut() -> &'static mut bool {
    let cell = NewUnitsEnabled_99.get_or_init(|| unsafe { __static_init_NewUnitsEnabled_99() });
    &mut (*(cell as *const NewUnitsEnabled_99_SyncCell<bool> as *mut NewUnitsEnabled_99_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SecretUnitsEnabled_100_SyncCell<T>(T);
impl<T> std::ops::Deref for SecretUnitsEnabled_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SecretUnitsEnabled_100_SyncCell<T> {}
unsafe impl<T> Send for SecretUnitsEnabled_100_SyncCell<T> {}

unsafe fn __static_init_SecretUnitsEnabled_100() -> SecretUnitsEnabled_100_SyncCell<bool> {
    SecretUnitsEnabled_100_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SecretUnitsEnabled_100: std::sync::OnceLock<SecretUnitsEnabled_100_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SecretUnitsEnabled_100_get() -> &'static bool {
    &SecretUnitsEnabled_100.get_or_init(|| unsafe { __static_init_SecretUnitsEnabled_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SecretUnitsEnabled_100_get_mut() -> &'static mut bool {
    let cell = SecretUnitsEnabled_100.get_or_init(|| unsafe { __static_init_SecretUnitsEnabled_100() });
    &mut (*(cell as *const SecretUnitsEnabled_100_SyncCell<bool> as *mut SecretUnitsEnabled_100_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MTankDistance_101_SyncCell<T>(T);
impl<T> std::ops::Deref for MTankDistance_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MTankDistance_101_SyncCell<T> {}
unsafe impl<T> Send for MTankDistance_101_SyncCell<T> {}

unsafe fn __static_init_MTankDistance_101() -> MTankDistance_101_SyncCell<i32> {
    MTankDistance_101_SyncCell(unsafe {  15 
    })
}

/// The static, initialised exactly once.
pub static MTankDistance_101: std::sync::OnceLock<MTankDistance_101_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MTankDistance_101_get() -> &'static i32 {
    &MTankDistance_101.get_or_init(|| unsafe { __static_init_MTankDistance_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MTankDistance_101_get_mut() -> &'static mut i32 {
    let cell = MTankDistance_101.get_or_init(|| unsafe { __static_init_MTankDistance_101() });
    &mut (*(cell as *const MTankDistance_101_SyncCell<i32> as *mut MTankDistance_101_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverrideNewUnitsEnabled_102_SyncCell<T>(T);
impl<T> std::ops::Deref for OverrideNewUnitsEnabled_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverrideNewUnitsEnabled_102_SyncCell<T> {}
unsafe impl<T> Send for OverrideNewUnitsEnabled_102_SyncCell<T> {}

unsafe fn __static_init_OverrideNewUnitsEnabled_102() -> OverrideNewUnitsEnabled_102_SyncCell<bool> {
    OverrideNewUnitsEnabled_102_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static OverrideNewUnitsEnabled_102: std::sync::OnceLock<OverrideNewUnitsEnabled_102_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverrideNewUnitsEnabled_102_get() -> &'static bool {
    &OverrideNewUnitsEnabled_102.get_or_init(|| unsafe { __static_init_OverrideNewUnitsEnabled_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverrideNewUnitsEnabled_102_get_mut() -> &'static mut bool {
    let cell = OverrideNewUnitsEnabled_102.get_or_init(|| unsafe { __static_init_OverrideNewUnitsEnabled_102() });
    &mut (*(cell as *const OverrideNewUnitsEnabled_102_SyncCell<bool> as *mut OverrideNewUnitsEnabled_102_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CarrierLaunchDelay_103_SyncCell<T>(T);
impl<T> std::ops::Deref for CarrierLaunchDelay_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CarrierLaunchDelay_103_SyncCell<T> {}
unsafe impl<T> Send for CarrierLaunchDelay_103_SyncCell<T> {}

unsafe fn __static_init_CarrierLaunchDelay_103() -> CarrierLaunchDelay_103_SyncCell<i32> {
    CarrierLaunchDelay_103_SyncCell(unsafe {  60 
    })
}

/// The static, initialised exactly once.
pub static CarrierLaunchDelay_103: std::sync::OnceLock<CarrierLaunchDelay_103_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CarrierLaunchDelay_103_get() -> &'static i32 {
    &CarrierLaunchDelay_103.get_or_init(|| unsafe { __static_init_CarrierLaunchDelay_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CarrierLaunchDelay_103_get_mut() -> &'static mut i32 {
    let cell = CarrierLaunchDelay_103.get_or_init(|| unsafe { __static_init_CarrierLaunchDelay_103() });
    &mut (*(cell as *const CarrierLaunchDelay_103_SyncCell<i32> as *mut CarrierLaunchDelay_103_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewINIFormat_104_SyncCell<T>(T);
impl<T> std::ops::Deref for NewINIFormat_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewINIFormat_104_SyncCell<T> {}
unsafe impl<T> Send for NewINIFormat_104_SyncCell<T> {}

unsafe fn __static_init_NewINIFormat_104() -> NewINIFormat_104_SyncCell<i32> {
    NewINIFormat_104_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static NewINIFormat_104: std::sync::OnceLock<NewINIFormat_104_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_104_get() -> &'static i32 {
    &NewINIFormat_104.get_or_init(|| unsafe { __static_init_NewINIFormat_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_104_get_mut() -> &'static mut i32 {
    let cell = NewINIFormat_104.get_or_init(|| unsafe { __static_init_NewINIFormat_104() });
    &mut (*(cell as *const NewINIFormat_104_SyncCell<i32> as *mut NewINIFormat_104_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TimeQuake_105_SyncCell<T>(T);
impl<T> std::ops::Deref for TimeQuake_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TimeQuake_105_SyncCell<T> {}
unsafe impl<T> Send for TimeQuake_105_SyncCell<T> {}

unsafe fn __static_init_TimeQuake_105() -> TimeQuake_105_SyncCell<bool> {
    TimeQuake_105_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static TimeQuake_105: std::sync::OnceLock<TimeQuake_105_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TimeQuake_105_get() -> &'static bool {
    &TimeQuake_105.get_or_init(|| unsafe { __static_init_TimeQuake_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TimeQuake_105_get_mut() -> &'static mut bool {
    let cell = TimeQuake_105.get_or_init(|| unsafe { __static_init_TimeQuake_105() });
    &mut (*(cell as *const TimeQuake_105_SyncCell<bool> as *mut TimeQuake_105_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PendingTimeQuake_106_SyncCell<T>(T);
impl<T> std::ops::Deref for PendingTimeQuake_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PendingTimeQuake_106_SyncCell<T> {}
unsafe impl<T> Send for PendingTimeQuake_106_SyncCell<T> {}

unsafe fn __static_init_PendingTimeQuake_106() -> PendingTimeQuake_106_SyncCell<bool> {
    PendingTimeQuake_106_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PendingTimeQuake_106: std::sync::OnceLock<PendingTimeQuake_106_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PendingTimeQuake_106_get() -> &'static bool {
    &PendingTimeQuake_106.get_or_init(|| unsafe { __static_init_PendingTimeQuake_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PendingTimeQuake_106_get_mut() -> &'static mut bool {
    let cell = PendingTimeQuake_106.get_or_init(|| unsafe { __static_init_PendingTimeQuake_106() });
    &mut (*(cell as *const PendingTimeQuake_106_SyncCell<bool> as *mut PendingTimeQuake_106_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TimeQuakeCenter_107_SyncCell<T>(T);
impl<T> std::ops::Deref for TimeQuakeCenter_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TimeQuakeCenter_107_SyncCell<T> {}
unsafe impl<T> Send for TimeQuakeCenter_107_SyncCell<T> {}

unsafe fn __static_init_TimeQuakeCenter_107() -> TimeQuakeCenter_107_SyncCell<i64> {
    TimeQuakeCenter_107_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static TimeQuakeCenter_107: std::sync::OnceLock<TimeQuakeCenter_107_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TimeQuakeCenter_107_get() -> &'static i64 {
    &TimeQuakeCenter_107.get_or_init(|| unsafe { __static_init_TimeQuakeCenter_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TimeQuakeCenter_107_get_mut() -> &'static mut i64 {
    let cell = TimeQuakeCenter_107.get_or_init(|| unsafe { __static_init_TimeQuakeCenter_107() });
    &mut (*(cell as *const TimeQuakeCenter_107_SyncCell<i64> as *mut TimeQuakeCenter_107_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct QuakeUnitDamage_108_SyncCell<T>(T);
impl<T> std::ops::Deref for QuakeUnitDamage_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for QuakeUnitDamage_108_SyncCell<T> {}
unsafe impl<T> Send for QuakeUnitDamage_108_SyncCell<T> {}

unsafe fn __static_init_QuakeUnitDamage_108() -> QuakeUnitDamage_108_SyncCell<fixed> {
    QuakeUnitDamage_108_SyncCell(unsafe { 
        {
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_1(&raw mut __v, 768);
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static QuakeUnitDamage_108: std::sync::OnceLock<QuakeUnitDamage_108_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn QuakeUnitDamage_108_get() -> &'static fixed {
    &QuakeUnitDamage_108.get_or_init(|| unsafe { __static_init_QuakeUnitDamage_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn QuakeUnitDamage_108_get_mut() -> &'static mut fixed {
    let cell = QuakeUnitDamage_108.get_or_init(|| unsafe { __static_init_QuakeUnitDamage_108() });
    &mut (*(cell as *const QuakeUnitDamage_108_SyncCell<fixed> as *mut QuakeUnitDamage_108_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct QuakeBuildingDamage_109_SyncCell<T>(T);
impl<T> std::ops::Deref for QuakeBuildingDamage_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for QuakeBuildingDamage_109_SyncCell<T> {}
unsafe impl<T> Send for QuakeBuildingDamage_109_SyncCell<T> {}

unsafe fn __static_init_QuakeBuildingDamage_109() -> QuakeBuildingDamage_109_SyncCell<fixed> {
    QuakeBuildingDamage_109_SyncCell(unsafe { 
        {
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_1(&raw mut __v, 768);
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static QuakeBuildingDamage_109: std::sync::OnceLock<QuakeBuildingDamage_109_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn QuakeBuildingDamage_109_get() -> &'static fixed {
    &QuakeBuildingDamage_109.get_or_init(|| unsafe { __static_init_QuakeBuildingDamage_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn QuakeBuildingDamage_109_get_mut() -> &'static mut fixed {
    let cell = QuakeBuildingDamage_109.get_or_init(|| unsafe { __static_init_QuakeBuildingDamage_109() });
    &mut (*(cell as *const QuakeBuildingDamage_109_SyncCell<fixed> as *mut QuakeBuildingDamage_109_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct QuakeInfantryDamage_110_SyncCell<T>(T);
impl<T> std::ops::Deref for QuakeInfantryDamage_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for QuakeInfantryDamage_110_SyncCell<T> {}
unsafe impl<T> Send for QuakeInfantryDamage_110_SyncCell<T> {}

unsafe fn __static_init_QuakeInfantryDamage_110() -> QuakeInfantryDamage_110_SyncCell<i32> {
    QuakeInfantryDamage_110_SyncCell(unsafe {  25 
    })
}

/// The static, initialised exactly once.
pub static QuakeInfantryDamage_110: std::sync::OnceLock<QuakeInfantryDamage_110_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn QuakeInfantryDamage_110_get() -> &'static i32 {
    &QuakeInfantryDamage_110.get_or_init(|| unsafe { __static_init_QuakeInfantryDamage_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn QuakeInfantryDamage_110_get_mut() -> &'static mut i32 {
    let cell = QuakeInfantryDamage_110.get_or_init(|| unsafe { __static_init_QuakeInfantryDamage_110() });
    &mut (*(cell as *const QuakeInfantryDamage_110_SyncCell<i32> as *mut QuakeInfantryDamage_110_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct QuakeDelay_111_SyncCell<T>(T);
impl<T> std::ops::Deref for QuakeDelay_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for QuakeDelay_111_SyncCell<T> {}
unsafe impl<T> Send for QuakeDelay_111_SyncCell<T> {}

unsafe fn __static_init_QuakeDelay_111() -> QuakeDelay_111_SyncCell<i32> {
    QuakeDelay_111_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static QuakeDelay_111: std::sync::OnceLock<QuakeDelay_111_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn QuakeDelay_111_get() -> &'static i32 {
    &QuakeDelay_111.get_or_init(|| unsafe { __static_init_QuakeDelay_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn QuakeDelay_111_get_mut() -> &'static mut i32 {
    let cell = QuakeDelay_111.get_or_init(|| unsafe { __static_init_QuakeDelay_111() });
    &mut (*(cell as *const QuakeDelay_111_SyncCell<i32> as *mut QuakeDelay_111_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChronoTankDuration_112_SyncCell<T>(T);
impl<T> std::ops::Deref for ChronoTankDuration_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChronoTankDuration_112_SyncCell<T> {}
unsafe impl<T> Send for ChronoTankDuration_112_SyncCell<T> {}

unsafe fn __static_init_ChronoTankDuration_112() -> ChronoTankDuration_112_SyncCell<fixed> {
    ChronoTankDuration_112_SyncCell(unsafe { 
        {
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_1(&raw mut __v, 768);
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ChronoTankDuration_112: std::sync::OnceLock<ChronoTankDuration_112_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChronoTankDuration_112_get() -> &'static fixed {
    &ChronoTankDuration_112.get_or_init(|| unsafe { __static_init_ChronoTankDuration_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChronoTankDuration_112_get_mut() -> &'static mut fixed {
    let cell = ChronoTankDuration_112.get_or_init(|| unsafe { __static_init_ChronoTankDuration_112() });
    &mut (*(cell as *const ChronoTankDuration_112_SyncCell<fixed> as *mut ChronoTankDuration_112_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EngineerDamage_113_SyncCell<T>(T);
impl<T> std::ops::Deref for EngineerDamage_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EngineerDamage_113_SyncCell<T> {}
unsafe impl<T> Send for EngineerDamage_113_SyncCell<T> {}

unsafe fn __static_init_EngineerDamage_113() -> EngineerDamage_113_SyncCell<fixed> {
    EngineerDamage_113_SyncCell(unsafe { 
        {
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_1(&raw mut __v, 85);
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static EngineerDamage_113: std::sync::OnceLock<EngineerDamage_113_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EngineerDamage_113_get() -> &'static fixed {
    &EngineerDamage_113.get_or_init(|| unsafe { __static_init_EngineerDamage_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EngineerDamage_113_get_mut() -> &'static mut fixed {
    let cell = EngineerDamage_113.get_or_init(|| unsafe { __static_init_EngineerDamage_113() });
    &mut (*(cell as *const EngineerDamage_113_SyncCell<fixed> as *mut EngineerDamage_113_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EngineerCaptureLevel_114_SyncCell<T>(T);
impl<T> std::ops::Deref for EngineerCaptureLevel_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EngineerCaptureLevel_114_SyncCell<T> {}
unsafe impl<T> Send for EngineerCaptureLevel_114_SyncCell<T> {}

unsafe fn __static_init_EngineerCaptureLevel_114() -> EngineerCaptureLevel_114_SyncCell<fixed> {
    EngineerCaptureLevel_114_SyncCell(unsafe { 
        {
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_1(&raw mut __v, 64);
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static EngineerCaptureLevel_114: std::sync::OnceLock<EngineerCaptureLevel_114_SyncCell<fixed>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EngineerCaptureLevel_114_get() -> &'static fixed {
    &EngineerCaptureLevel_114.get_or_init(|| unsafe { __static_init_EngineerCaptureLevel_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EngineerCaptureLevel_114_get_mut() -> &'static mut fixed {
    let cell = EngineerCaptureLevel_114.get_or_init(|| unsafe { __static_init_EngineerCaptureLevel_114() });
    &mut (*(cell as *const EngineerCaptureLevel_114_SyncCell<fixed> as *mut EngineerCaptureLevel_114_SyncCell<fixed>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Hard_Error_Occured_115_SyncCell<T>(T);
impl<T> std::ops::Deref for Hard_Error_Occured_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Hard_Error_Occured_115_SyncCell<T> {}
unsafe impl<T> Send for Hard_Error_Occured_115_SyncCell<T> {}

unsafe fn __static_init_Hard_Error_Occured_115() -> Hard_Error_Occured_115_SyncCell<u16> {
    Hard_Error_Occured_115_SyncCell(unsafe {  0_u16 
    })
}

/// The static, initialised exactly once.
pub static Hard_Error_Occured_115: std::sync::OnceLock<Hard_Error_Occured_115_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Hard_Error_Occured_115_get() -> &'static u16 {
    &Hard_Error_Occured_115.get_or_init(|| unsafe { __static_init_Hard_Error_Occured_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Hard_Error_Occured_115_get_mut() -> &'static mut u16 {
    let cell = Hard_Error_Occured_115.get_or_init(|| unsafe { __static_init_Hard_Error_Occured_115() });
    &mut (*(cell as *const Hard_Error_Occured_115_SyncCell<u16> as *mut Hard_Error_Occured_115_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WWMouse_116_SyncCell<T>(T);
impl<T> std::ops::Deref for WWMouse_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WWMouse_116_SyncCell<T> {}
unsafe impl<T> Send for WWMouse_116_SyncCell<T> {}

unsafe fn __static_init_WWMouse_116() -> WWMouse_116_SyncCell<*mut WWMouseClass> {
    WWMouse_116_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WWMouse_116: std::sync::OnceLock<WWMouse_116_SyncCell<*mut WWMouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_116_get() -> &'static *mut WWMouseClass {
    &WWMouse_116.get_or_init(|| unsafe { __static_init_WWMouse_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_116_get_mut() -> &'static mut *mut WWMouseClass {
    let cell = WWMouse_116.get_or_init(|| unsafe { __static_init_WWMouse_116() });
    &mut (*(cell as *const WWMouse_116_SyncCell<*mut WWMouseClass> as *mut WWMouse_116_SyncCell<*mut WWMouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SysMemPage_117_SyncCell<T>(T);
impl<T> std::ops::Deref for SysMemPage_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SysMemPage_117_SyncCell<T> {}
unsafe impl<T> Send for SysMemPage_117_SyncCell<T> {}

unsafe fn __static_init_SysMemPage_117() -> SysMemPage_117_SyncCell<GraphicBufferClass> {
    SysMemPage_117_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            GraphicBufferClass::construct_1(&raw mut __v, 356, 200, std::ptr::null_mut());
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SysMemPage_117: std::sync::OnceLock<SysMemPage_117_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SysMemPage_117_get() -> &'static GraphicBufferClass {
    &SysMemPage_117.get_or_init(|| unsafe { __static_init_SysMemPage_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SysMemPage_117_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SysMemPage_117.get_or_init(|| unsafe { __static_init_SysMemPage_117() });
    &mut (*(cell as *const SysMemPage_117_SyncCell<GraphicBufferClass> as *mut SysMemPage_117_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowsTimer_118_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowsTimer_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowsTimer_118_SyncCell<T> {}
unsafe impl<T> Send for WindowsTimer_118_SyncCell<T> {}

unsafe fn __static_init_WindowsTimer_118() -> WindowsTimer_118_SyncCell<*mut WinTimerClass> {
    WindowsTimer_118_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WindowsTimer_118: std::sync::OnceLock<WindowsTimer_118_SyncCell<*mut WinTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowsTimer_118_get() -> &'static *mut WinTimerClass {
    &WindowsTimer_118.get_or_init(|| unsafe { __static_init_WindowsTimer_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowsTimer_118_get_mut() -> &'static mut *mut WinTimerClass {
    let cell = WindowsTimer_118.get_or_init(|| unsafe { __static_init_WindowsTimer_118() });
    &mut (*(cell as *const WindowsTimer_118_SyncCell<*mut WinTimerClass> as *mut WindowsTimer_118_SyncCell<*mut WinTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenWidth_119_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenWidth_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenWidth_119_SyncCell<T> {}
unsafe impl<T> Send for ScreenWidth_119_SyncCell<T> {}

unsafe fn __static_init_ScreenWidth_119() -> ScreenWidth_119_SyncCell<i32> {
    ScreenWidth_119_SyncCell(unsafe {  3072 
    })
}

/// The static, initialised exactly once.
pub static ScreenWidth_119: std::sync::OnceLock<ScreenWidth_119_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenWidth_119_get() -> &'static i32 {
    &ScreenWidth_119.get_or_init(|| unsafe { __static_init_ScreenWidth_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenWidth_119_get_mut() -> &'static mut i32 {
    let cell = ScreenWidth_119.get_or_init(|| unsafe { __static_init_ScreenWidth_119() });
    &mut (*(cell as *const ScreenWidth_119_SyncCell<i32> as *mut ScreenWidth_119_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenHeight_120_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenHeight_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenHeight_120_SyncCell<T> {}
unsafe impl<T> Send for ScreenHeight_120_SyncCell<T> {}

unsafe fn __static_init_ScreenHeight_120() -> ScreenHeight_120_SyncCell<i32> {
    ScreenHeight_120_SyncCell(unsafe {  3072 
    })
}

/// The static, initialised exactly once.
pub static ScreenHeight_120: std::sync::OnceLock<ScreenHeight_120_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenHeight_120_get() -> &'static i32 {
    &ScreenHeight_120.get_or_init(|| unsafe { __static_init_ScreenHeight_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenHeight_120_get_mut() -> &'static mut i32 {
    let cell = ScreenHeight_120.get_or_init(|| unsafe { __static_init_ScreenHeight_120() });
    &mut (*(cell as *const ScreenHeight_120_SyncCell<i32> as *mut ScreenHeight_120_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModeXBuff_121_SyncCell<T>(T);
impl<T> std::ops::Deref for ModeXBuff_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModeXBuff_121_SyncCell<T> {}
unsafe impl<T> Send for ModeXBuff_121_SyncCell<T> {}

unsafe fn __static_init_ModeXBuff_121() -> ModeXBuff_121_SyncCell<GraphicBufferClass> {
    ModeXBuff_121_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ModeXBuff_121: std::sync::OnceLock<ModeXBuff_121_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModeXBuff_121_get() -> &'static GraphicBufferClass {
    &ModeXBuff_121.get_or_init(|| unsafe { __static_init_ModeXBuff_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModeXBuff_121_get_mut() -> &'static mut GraphicBufferClass {
    let cell = ModeXBuff_121.get_or_init(|| unsafe { __static_init_ModeXBuff_121() });
    &mut (*(cell as *const ModeXBuff_121_SyncCell<GraphicBufferClass> as *mut ModeXBuff_121_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InMovie_122_SyncCell<T>(T);
impl<T> std::ops::Deref for InMovie_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InMovie_122_SyncCell<T> {}
unsafe impl<T> Send for InMovie_122_SyncCell<T> {}

unsafe fn __static_init_InMovie_122() -> InMovie_122_SyncCell<bool> {
    InMovie_122_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static InMovie_122: std::sync::OnceLock<InMovie_122_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InMovie_122_get() -> &'static bool {
    &InMovie_122.get_or_init(|| unsafe { __static_init_InMovie_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InMovie_122_get_mut() -> &'static mut bool {
    let cell = InMovie_122.get_or_init(|| unsafe { __static_init_InMovie_122() });
    &mut (*(cell as *const InMovie_122_SyncCell<bool> as *mut InMovie_122_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct hInstance_123_SyncCell<T>(T);
impl<T> std::ops::Deref for hInstance_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for hInstance_123_SyncCell<T> {}
unsafe impl<T> Send for hInstance_123_SyncCell<T> {}

unsafe fn __static_init_hInstance_123() -> hInstance_123_SyncCell<*mut c_void> {
    hInstance_123_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static hInstance_123: std::sync::OnceLock<hInstance_123_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn hInstance_123_get() -> &'static *mut c_void {
    &hInstance_123.get_or_init(|| unsafe { __static_init_hInstance_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn hInstance_123_get_mut() -> &'static mut *mut c_void {
    let cell = hInstance_123.get_or_init(|| unsafe { __static_init_hInstance_123() });
    &mut (*(cell as *const hInstance_123_SyncCell<*mut c_void> as *mut hInstance_123_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllDone_124_SyncCell<T>(T);
impl<T> std::ops::Deref for AllDone_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllDone_124_SyncCell<T> {}
unsafe impl<T> Send for AllDone_124_SyncCell<T> {}

unsafe fn __static_init_AllDone_124() -> AllDone_124_SyncCell<i32> {
    AllDone_124_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static AllDone_124: std::sync::OnceLock<AllDone_124_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllDone_124_get() -> &'static i32 {
    &AllDone_124.get_or_init(|| unsafe { __static_init_AllDone_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllDone_124_get_mut() -> &'static mut i32 {
    let cell = AllDone_124.get_or_init(|| unsafe { __static_init_AllDone_124() });
    &mut (*(cell as *const AllDone_124_SyncCell<i32> as *mut AllDone_124_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameInFocus_125_SyncCell<T>(T);
impl<T> std::ops::Deref for GameInFocus_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameInFocus_125_SyncCell<T> {}
unsafe impl<T> Send for GameInFocus_125_SyncCell<T> {}

unsafe fn __static_init_GameInFocus_125() -> GameInFocus_125_SyncCell<bool> {
    GameInFocus_125_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameInFocus_125: std::sync::OnceLock<GameInFocus_125_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_125_get() -> &'static bool {
    &GameInFocus_125.get_or_init(|| unsafe { __static_init_GameInFocus_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_125_get_mut() -> &'static mut bool {
    let cell = GameInFocus_125.get_or_init(|| unsafe { __static_init_GameInFocus_125() });
    &mut (*(cell as *const GameInFocus_125_SyncCell<bool> as *mut GameInFocus_125_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FastKey_126_SyncCell<T>(T);
impl<T> std::ops::Deref for FastKey_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FastKey_126_SyncCell<T> {}
unsafe impl<T> Send for FastKey_126_SyncCell<T> {}

unsafe fn __static_init_FastKey_126() -> FastKey_126_SyncCell<PKey> {
    FastKey_126_SyncCell(unsafe { 
    {
        let mut __v: PKey = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static FastKey_126: std::sync::OnceLock<FastKey_126_SyncCell<PKey>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FastKey_126_get() -> &'static PKey {
    &FastKey_126.get_or_init(|| unsafe { __static_init_FastKey_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FastKey_126_get_mut() -> &'static mut PKey {
    let cell = FastKey_126.get_or_init(|| unsafe { __static_init_FastKey_126() });
    &mut (*(cell as *const FastKey_126_SyncCell<PKey> as *mut FastKey_126_SyncCell<PKey>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NameOverride_127_SyncCell<T>(T);
impl<T> std::ops::Deref for NameOverride_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NameOverride_127_SyncCell<T> {}
unsafe impl<T> Send for NameOverride_127_SyncCell<T> {}

unsafe fn __static_init_NameOverride_127() -> NameOverride_127_SyncCell<[*const c_char; 25]> {
    NameOverride_127_SyncCell(unsafe {  [std::ptr::null(); 25] 
    })
}

/// The static, initialised exactly once.
pub static NameOverride_127: std::sync::OnceLock<NameOverride_127_SyncCell<[*const c_char; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NameOverride_127_get() -> &'static [*const c_char; 25] {
    &NameOverride_127.get_or_init(|| unsafe { __static_init_NameOverride_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NameOverride_127_get_mut() -> &'static mut [*const c_char; 25] {
    let cell = NameOverride_127.get_or_init(|| unsafe { __static_init_NameOverride_127() });
    &mut (*(cell as *const NameOverride_127_SyncCell<[*const c_char; 25]> as *mut NameOverride_127_SyncCell<[*const c_char; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NameIDOverride_128_SyncCell<T>(T);
impl<T> std::ops::Deref for NameIDOverride_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NameIDOverride_128_SyncCell<T> {}
unsafe impl<T> Send for NameIDOverride_128_SyncCell<T> {}

unsafe fn __static_init_NameIDOverride_128() -> NameIDOverride_128_SyncCell<[i32; 25]> {
    NameIDOverride_128_SyncCell(unsafe {  [0_i32; 25] 
    })
}

/// The static, initialised exactly once.
pub static NameIDOverride_128: std::sync::OnceLock<NameIDOverride_128_SyncCell<[i32; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NameIDOverride_128_get() -> &'static [i32; 25] {
    &NameIDOverride_128.get_or_init(|| unsafe { __static_init_NameIDOverride_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NameIDOverride_128_get_mut() -> &'static mut [i32; 25] {
    let cell = NameIDOverride_128.get_or_init(|| unsafe { __static_init_NameIDOverride_128() });
    &mut (*(cell as *const NameIDOverride_128_SyncCell<[i32; 25]> as *mut NameIDOverride_128_SyncCell<[i32; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MissionControl_129_SyncCell<T>(T);
impl<T> std::ops::Deref for MissionControl_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MissionControl_129_SyncCell<T> {}
unsafe impl<T> Send for MissionControl_129_SyncCell<T> {}

unsafe fn __static_init_MissionControl_129() -> MissionControl_129_SyncCell<[MissionControlClass; 23]> {
    MissionControl_129_SyncCell(unsafe { 
        std::array::from_fn::<_, 23, _>(|_| {
            let mut __v: MissionControlClass = std::mem::zeroed();
            MissionControlClass::construct_default(&raw mut __v);
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static MissionControl_129: std::sync::OnceLock<MissionControl_129_SyncCell<[MissionControlClass; 23]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MissionControl_129_get() -> &'static [MissionControlClass; 23] {
    &MissionControl_129.get_or_init(|| unsafe { __static_init_MissionControl_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MissionControl_129_get_mut() -> &'static mut [MissionControlClass; 23] {
    let cell = MissionControl_129.get_or_init(|| unsafe { __static_init_MissionControl_129() });
    &mut (*(cell as *const MissionControl_129_SyncCell<[MissionControlClass; 23]> as *mut MissionControl_129_SyncCell<[MissionControlClass; 23]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TutorialText_130_SyncCell<T>(T);
impl<T> std::ops::Deref for TutorialText_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TutorialText_130_SyncCell<T> {}
unsafe impl<T> Send for TutorialText_130_SyncCell<T> {}

unsafe fn __static_init_TutorialText_130() -> TutorialText_130_SyncCell<[*const c_char; 225]> {
    TutorialText_130_SyncCell(unsafe {  [std::ptr::null(); 225] 
    })
}

/// The static, initialised exactly once.
pub static TutorialText_130: std::sync::OnceLock<TutorialText_130_SyncCell<[*const c_char; 225]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TutorialText_130_get() -> &'static [*const c_char; 225] {
    &TutorialText_130.get_or_init(|| unsafe { __static_init_TutorialText_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TutorialText_130_get_mut() -> &'static mut [*const c_char; 225] {
    let cell = TutorialText_130.get_or_init(|| unsafe { __static_init_TutorialText_130() });
    &mut (*(cell as *const TutorialText_130_SyncCell<[*const c_char; 225]> as *mut TutorialText_130_SyncCell<[*const c_char; 225]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RuleINI_131_SyncCell<T>(T);
impl<T> std::ops::Deref for RuleINI_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RuleINI_131_SyncCell<T> {}
unsafe impl<T> Send for RuleINI_131_SyncCell<T> {}

unsafe fn __static_init_RuleINI_131() -> RuleINI_131_SyncCell<CCINIClass> {
    RuleINI_131_SyncCell(unsafe { 
    {
        let mut __v: CCINIClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static RuleINI_131: std::sync::OnceLock<RuleINI_131_SyncCell<CCINIClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RuleINI_131_get() -> &'static CCINIClass {
    &RuleINI_131.get_or_init(|| unsafe { __static_init_RuleINI_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RuleINI_131_get_mut() -> &'static mut CCINIClass {
    let cell = RuleINI_131.get_or_init(|| unsafe { __static_init_RuleINI_131() });
    &mut (*(cell as *const RuleINI_131_SyncCell<CCINIClass> as *mut RuleINI_131_SyncCell<CCINIClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AftermathINI_132_SyncCell<T>(T);
impl<T> std::ops::Deref for AftermathINI_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AftermathINI_132_SyncCell<T> {}
unsafe impl<T> Send for AftermathINI_132_SyncCell<T> {}

unsafe fn __static_init_AftermathINI_132() -> AftermathINI_132_SyncCell<CCINIClass> {
    AftermathINI_132_SyncCell(unsafe { 
        {
            let mut __v: CCINIClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AftermathINI_132: std::sync::OnceLock<AftermathINI_132_SyncCell<CCINIClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AftermathINI_132_get() -> &'static CCINIClass {
    &AftermathINI_132.get_or_init(|| unsafe { __static_init_AftermathINI_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AftermathINI_132_get_mut() -> &'static mut CCINIClass {
    let cell = AftermathINI_132.get_or_init(|| unsafe { __static_init_AftermathINI_132() });
    &mut (*(cell as *const AftermathINI_132_SyncCell<CCINIClass> as *mut AftermathINI_132_SyncCell<CCINIClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_133_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_133_SyncCell<T> {}
unsafe impl<T> Send for Rule_133_SyncCell<T> {}

unsafe fn __static_init_Rule_133() -> Rule_133_SyncCell<RulesClass> {
    Rule_133_SyncCell(unsafe { 
    {
        let mut __v: RulesClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_133: std::sync::OnceLock<Rule_133_SyncCell<RulesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_133_get() -> &'static RulesClass {
    &Rule_133.get_or_init(|| unsafe { __static_init_Rule_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_133_get_mut() -> &'static mut RulesClass {
    let cell = Rule_133.get_or_init(|| unsafe { __static_init_Rule_133() });
    &mut (*(cell as *const Rule_133_SyncCell<RulesClass> as *mut Rule_133_SyncCell<RulesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_134_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_134_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_134_SyncCell<T> {}

unsafe fn __static_init_Keyboard_134() -> Keyboard_134_SyncCell<*mut KeyboardClass> {
    Keyboard_134_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Keyboard_134: std::sync::OnceLock<Keyboard_134_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_134_get() -> &'static *mut KeyboardClass {
    &Keyboard_134.get_or_init(|| unsafe { __static_init_Keyboard_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_134_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_134.get_or_init(|| unsafe { __static_init_Keyboard_134() });
    &mut (*(cell as *const Keyboard_134_SyncCell<*mut KeyboardClass> as *mut Keyboard_134_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_135_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_135_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_135_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_135() -> ColorRemaps_135_SyncCell<[RemapControlType; 11]> {
    ColorRemaps_135_SyncCell(unsafe {  [<RemapControlType>::default(); 11] 
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_135: std::sync::OnceLock<ColorRemaps_135_SyncCell<[RemapControlType; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_135_get() -> &'static [RemapControlType; 11] {
    &ColorRemaps_135.get_or_init(|| unsafe { __static_init_ColorRemaps_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_135_get_mut() -> &'static mut [RemapControlType; 11] {
    let cell = ColorRemaps_135.get_or_init(|| unsafe { __static_init_ColorRemaps_135() });
    &mut (*(cell as *const ColorRemaps_135_SyncCell<[RemapControlType; 11]> as *mut ColorRemaps_135_SyncCell<[RemapControlType; 11]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MetalScheme_136_SyncCell<T>(T);
impl<T> std::ops::Deref for MetalScheme_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MetalScheme_136_SyncCell<T> {}
unsafe impl<T> Send for MetalScheme_136_SyncCell<T> {}

unsafe fn __static_init_MetalScheme_136() -> MetalScheme_136_SyncCell<RemapControlType> {
    MetalScheme_136_SyncCell(unsafe {  <RemapControlType>::default() 
    })
}

/// The static, initialised exactly once.
pub static MetalScheme_136: std::sync::OnceLock<MetalScheme_136_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MetalScheme_136_get() -> &'static RemapControlType {
    &MetalScheme_136.get_or_init(|| unsafe { __static_init_MetalScheme_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MetalScheme_136_get_mut() -> &'static mut RemapControlType {
    let cell = MetalScheme_136.get_or_init(|| unsafe { __static_init_MetalScheme_136() });
    &mut (*(cell as *const MetalScheme_136_SyncCell<RemapControlType> as *mut MetalScheme_136_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GreyScheme_137_SyncCell<T>(T);
impl<T> std::ops::Deref for GreyScheme_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GreyScheme_137_SyncCell<T> {}
unsafe impl<T> Send for GreyScheme_137_SyncCell<T> {}

unsafe fn __static_init_GreyScheme_137() -> GreyScheme_137_SyncCell<RemapControlType> {
    GreyScheme_137_SyncCell(unsafe {  <RemapControlType>::default() 
    })
}

/// The static, initialised exactly once.
pub static GreyScheme_137: std::sync::OnceLock<GreyScheme_137_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GreyScheme_137_get() -> &'static RemapControlType {
    &GreyScheme_137.get_or_init(|| unsafe { __static_init_GreyScheme_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GreyScheme_137_get_mut() -> &'static mut RemapControlType {
    let cell = GreyScheme_137.get_or_init(|| unsafe { __static_init_GreyScheme_137() });
    &mut (*(cell as *const GreyScheme_137_SyncCell<RemapControlType> as *mut GreyScheme_137_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NonCriticalRandomNumber_138_SyncCell<T>(T);
impl<T> std::ops::Deref for NonCriticalRandomNumber_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NonCriticalRandomNumber_138_SyncCell<T> {}
unsafe impl<T> Send for NonCriticalRandomNumber_138_SyncCell<T> {}

unsafe fn __static_init_NonCriticalRandomNumber_138() -> NonCriticalRandomNumber_138_SyncCell<RandomClass> {
    NonCriticalRandomNumber_138_SyncCell(unsafe { 
        {
            let mut __v: RandomClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static NonCriticalRandomNumber_138: std::sync::OnceLock<NonCriticalRandomNumber_138_SyncCell<RandomClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NonCriticalRandomNumber_138_get() -> &'static RandomClass {
    &NonCriticalRandomNumber_138.get_or_init(|| unsafe { __static_init_NonCriticalRandomNumber_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NonCriticalRandomNumber_138_get_mut() -> &'static mut RandomClass {
    let cell = NonCriticalRandomNumber_138.get_or_init(|| unsafe { __static_init_NonCriticalRandomNumber_138() });
    &mut (*(cell as *const NonCriticalRandomNumber_138_SyncCell<RandomClass> as *mut NonCriticalRandomNumber_138_SyncCell<RandomClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CryptRandom_139_SyncCell<T>(T);
impl<T> std::ops::Deref for CryptRandom_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CryptRandom_139_SyncCell<T> {}
unsafe impl<T> Send for CryptRandom_139_SyncCell<T> {}

unsafe fn __static_init_CryptRandom_139() -> CryptRandom_139_SyncCell<RandomStraw> {
    CryptRandom_139_SyncCell(unsafe { 
        {
            let mut __v: RandomStraw = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CryptRandom_139: std::sync::OnceLock<CryptRandom_139_SyncCell<RandomStraw>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CryptRandom_139_get() -> &'static RandomStraw {
    &CryptRandom_139.get_or_init(|| unsafe { __static_init_CryptRandom_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CryptRandom_139_get_mut() -> &'static mut RandomStraw {
    let cell = CryptRandom_139.get_or_init(|| unsafe { __static_init_CryptRandom_139() });
    &mut (*(cell as *const CryptRandom_139_SyncCell<RandomStraw> as *mut CryptRandom_139_SyncCell<RandomStraw>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_140_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_140_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_140_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_140() -> CurrentObject_140_SyncCell<SelectedObjectsType> {
    CurrentObject_140_SyncCell(unsafe { 
        {
            let mut __v: SelectedObjectsType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CurrentObject_140: std::sync::OnceLock<CurrentObject_140_SyncCell<SelectedObjectsType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_140_get() -> &'static SelectedObjectsType {
    &CurrentObject_140.get_or_init(|| unsafe { __static_init_CurrentObject_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_140_get_mut() -> &'static mut SelectedObjectsType {
    let cell = CurrentObject_140.get_or_init(|| unsafe { __static_init_CurrentObject_140() });
    &mut (*(cell as *const CurrentObject_140_SyncCell<SelectedObjectsType> as *mut CurrentObject_140_SyncCell<SelectedObjectsType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PreserveVQAScreen_141_SyncCell<T>(T);
impl<T> std::ops::Deref for PreserveVQAScreen_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PreserveVQAScreen_141_SyncCell<T> {}
unsafe impl<T> Send for PreserveVQAScreen_141_SyncCell<T> {}

unsafe fn __static_init_PreserveVQAScreen_141() -> PreserveVQAScreen_141_SyncCell<i32> {
    PreserveVQAScreen_141_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static PreserveVQAScreen_141: std::sync::OnceLock<PreserveVQAScreen_141_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PreserveVQAScreen_141_get() -> &'static i32 {
    &PreserveVQAScreen_141.get_or_init(|| unsafe { __static_init_PreserveVQAScreen_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PreserveVQAScreen_141_get_mut() -> &'static mut i32 {
    let cell = PreserveVQAScreen_141.get_or_init(|| unsafe { __static_init_PreserveVQAScreen_141() });
    &mut (*(cell as *const PreserveVQAScreen_141_SyncCell<i32> as *mut PreserveVQAScreen_141_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BreakoutAllowed_142_SyncCell<T>(T);
impl<T> std::ops::Deref for BreakoutAllowed_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BreakoutAllowed_142_SyncCell<T> {}
unsafe impl<T> Send for BreakoutAllowed_142_SyncCell<T> {}

unsafe fn __static_init_BreakoutAllowed_142() -> BreakoutAllowed_142_SyncCell<bool> {
    BreakoutAllowed_142_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static BreakoutAllowed_142: std::sync::OnceLock<BreakoutAllowed_142_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BreakoutAllowed_142_get() -> &'static bool {
    &BreakoutAllowed_142.get_or_init(|| unsafe { __static_init_BreakoutAllowed_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BreakoutAllowed_142_get_mut() -> &'static mut bool {
    let cell = BreakoutAllowed_142.get_or_init(|| unsafe { __static_init_BreakoutAllowed_142() });
    &mut (*(cell as *const BreakoutAllowed_142_SyncCell<bool> as *mut BreakoutAllowed_142_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brokeout_143_SyncCell<T>(T);
impl<T> std::ops::Deref for Brokeout_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brokeout_143_SyncCell<T> {}
unsafe impl<T> Send for Brokeout_143_SyncCell<T> {}

unsafe fn __static_init_Brokeout_143() -> Brokeout_143_SyncCell<bool> {
    Brokeout_143_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Brokeout_143: std::sync::OnceLock<Brokeout_143_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brokeout_143_get() -> &'static bool {
    &Brokeout_143.get_or_init(|| unsafe { __static_init_Brokeout_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brokeout_143_get_mut() -> &'static mut bool {
    let cell = Brokeout_143.get_or_init(|| unsafe { __static_init_Brokeout_143() });
    &mut (*(cell as *const Brokeout_143_SyncCell<bool> as *mut Brokeout_143_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SlowPalette_144_SyncCell<T>(T);
impl<T> std::ops::Deref for SlowPalette_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SlowPalette_144_SyncCell<T> {}
unsafe impl<T> Send for SlowPalette_144_SyncCell<T> {}

unsafe fn __static_init_SlowPalette_144() -> SlowPalette_144_SyncCell<bool> {
    SlowPalette_144_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SlowPalette_144: std::sync::OnceLock<SlowPalette_144_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SlowPalette_144_get() -> &'static bool {
    &SlowPalette_144.get_or_init(|| unsafe { __static_init_SlowPalette_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SlowPalette_144_get_mut() -> &'static mut bool {
    let cell = SlowPalette_144.get_or_init(|| unsafe { __static_init_SlowPalette_144() });
    &mut (*(cell as *const SlowPalette_144_SyncCell<bool> as *mut SlowPalette_144_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_145_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_145_SyncCell<T> {}
unsafe impl<T> Send for Scen_145_SyncCell<T> {}

unsafe fn __static_init_Scen_145() -> Scen_145_SyncCell<ScenarioClass> {
    Scen_145_SyncCell(unsafe { 
    {
        let mut __v: ScenarioClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_145: std::sync::OnceLock<Scen_145_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_145_get() -> &'static ScenarioClass {
    &Scen_145.get_or_init(|| unsafe { __static_init_Scen_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_145_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_145.get_or_init(|| unsafe { __static_init_Scen_145() });
    &mut (*(cell as *const Scen_145_SyncCell<ScenarioClass> as *mut Scen_145_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeakQueue_146_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeakQueue_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeakQueue_146_SyncCell<T> {}
unsafe impl<T> Send for SpeakQueue_146_SyncCell<T> {}

unsafe fn __static_init_SpeakQueue_146() -> SpeakQueue_146_SyncCell<VoxType> {
    SpeakQueue_146_SyncCell(unsafe {  VoxType_VOX_NONE 
    })
}

/// The static, initialised exactly once.
pub static SpeakQueue_146: std::sync::OnceLock<SpeakQueue_146_SyncCell<VoxType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeakQueue_146_get() -> &'static VoxType {
    &SpeakQueue_146.get_or_init(|| unsafe { __static_init_SpeakQueue_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeakQueue_146_get_mut() -> &'static mut VoxType {
    let cell = SpeakQueue_146.get_or_init(|| unsafe { __static_init_SpeakQueue_146() });
    &mut (*(cell as *const SpeakQueue_146_SyncCell<VoxType> as *mut SpeakQueue_146_SyncCell<VoxType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoresPresent_147_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoresPresent_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoresPresent_147_SyncCell<T> {}
unsafe impl<T> Send for ScoresPresent_147_SyncCell<T> {}

unsafe fn __static_init_ScoresPresent_147() -> ScoresPresent_147_SyncCell<bool> {
    ScoresPresent_147_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ScoresPresent_147: std::sync::OnceLock<ScoresPresent_147_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoresPresent_147_get() -> &'static bool {
    &ScoresPresent_147.get_or_init(|| unsafe { __static_init_ScoresPresent_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoresPresent_147_get_mut() -> &'static mut bool {
    let cell = ScoresPresent_147.get_or_init(|| unsafe { __static_init_ScoresPresent_147() });
    &mut (*(cell as *const ScoresPresent_147_SyncCell<bool> as *mut ScoresPresent_147_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllowVoice_148_SyncCell<T>(T);
impl<T> std::ops::Deref for AllowVoice_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllowVoice_148_SyncCell<T> {}
unsafe impl<T> Send for AllowVoice_148_SyncCell<T> {}

unsafe fn __static_init_AllowVoice_148() -> AllowVoice_148_SyncCell<bool> {
    AllowVoice_148_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static AllowVoice_148: std::sync::OnceLock<AllowVoice_148_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllowVoice_148_get() -> &'static bool {
    &AllowVoice_148.get_or_init(|| unsafe { __static_init_AllowVoice_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllowVoice_148_get_mut() -> &'static mut bool {
    let cell = AllowVoice_148.get_or_init(|| unsafe { __static_init_AllowVoice_148() });
    &mut (*(cell as *const AllowVoice_148_SyncCell<bool> as *mut AllowVoice_148_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_149_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_149_SyncCell<T> {}
unsafe impl<T> Send for Frame_149_SyncCell<T> {}

unsafe fn __static_init_Frame_149() -> Frame_149_SyncCell<i64> {
    Frame_149_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static Frame_149: std::sync::OnceLock<Frame_149_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_149_get() -> &'static i64 {
    &Frame_149.get_or_init(|| unsafe { __static_init_Frame_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_149_get_mut() -> &'static mut i64 {
    let cell = Frame_149.get_or_init(|| unsafe { __static_init_Frame_149() });
    &mut (*(cell as *const Frame_149_SyncCell<i64> as *mut Frame_149_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerWins_150_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerWins_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerWins_150_SyncCell<T> {}
unsafe impl<T> Send for PlayerWins_150_SyncCell<T> {}

unsafe fn __static_init_PlayerWins_150() -> PlayerWins_150_SyncCell<bool> {
    PlayerWins_150_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerWins_150: std::sync::OnceLock<PlayerWins_150_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerWins_150_get() -> &'static bool {
    &PlayerWins_150.get_or_init(|| unsafe { __static_init_PlayerWins_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerWins_150_get_mut() -> &'static mut bool {
    let cell = PlayerWins_150.get_or_init(|| unsafe { __static_init_PlayerWins_150() });
    &mut (*(cell as *const PlayerWins_150_SyncCell<bool> as *mut PlayerWins_150_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerLoses_151_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerLoses_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerLoses_151_SyncCell<T> {}
unsafe impl<T> Send for PlayerLoses_151_SyncCell<T> {}

unsafe fn __static_init_PlayerLoses_151() -> PlayerLoses_151_SyncCell<bool> {
    PlayerLoses_151_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerLoses_151: std::sync::OnceLock<PlayerLoses_151_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerLoses_151_get() -> &'static bool {
    &PlayerLoses_151.get_or_init(|| unsafe { __static_init_PlayerLoses_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerLoses_151_get_mut() -> &'static mut bool {
    let cell = PlayerLoses_151.get_or_init(|| unsafe { __static_init_PlayerLoses_151() });
    &mut (*(cell as *const PlayerLoses_151_SyncCell<bool> as *mut PlayerLoses_151_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerRestarts_152_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerRestarts_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerRestarts_152_SyncCell<T> {}
unsafe impl<T> Send for PlayerRestarts_152_SyncCell<T> {}

unsafe fn __static_init_PlayerRestarts_152() -> PlayerRestarts_152_SyncCell<bool> {
    PlayerRestarts_152_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerRestarts_152: std::sync::OnceLock<PlayerRestarts_152_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerRestarts_152_get() -> &'static bool {
    &PlayerRestarts_152.get_or_init(|| unsafe { __static_init_PlayerRestarts_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerRestarts_152_get_mut() -> &'static mut bool {
    let cell = PlayerRestarts_152.get_or_init(|| unsafe { __static_init_PlayerRestarts_152() });
    &mut (*(cell as *const PlayerRestarts_152_SyncCell<bool> as *mut PlayerRestarts_152_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerAborts_153_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerAborts_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerAborts_153_SyncCell<T> {}
unsafe impl<T> Send for PlayerAborts_153_SyncCell<T> {}

unsafe fn __static_init_PlayerAborts_153() -> PlayerAborts_153_SyncCell<bool> {
    PlayerAborts_153_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerAborts_153: std::sync::OnceLock<PlayerAborts_153_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerAborts_153_get() -> &'static bool {
    &PlayerAborts_153.get_or_init(|| unsafe { __static_init_PlayerAborts_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerAborts_153_get_mut() -> &'static mut bool {
    let cell = PlayerAborts_153.get_or_init(|| unsafe { __static_init_PlayerAborts_153() });
    &mut (*(cell as *const PlayerAborts_153_SyncCell<bool> as *mut PlayerAborts_153_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeechBuffer_154_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeechBuffer_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeechBuffer_154_SyncCell<T> {}
unsafe impl<T> Send for SpeechBuffer_154_SyncCell<T> {}

unsafe fn __static_init_SpeechBuffer_154() -> SpeechBuffer_154_SyncCell<[*mut c_void; 2]> {
    SpeechBuffer_154_SyncCell(unsafe {  [std::ptr::null_mut(); 2] 
    })
}

/// The static, initialised exactly once.
pub static SpeechBuffer_154: std::sync::OnceLock<SpeechBuffer_154_SyncCell<[*mut c_void; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeechBuffer_154_get() -> &'static [*mut c_void; 2] {
    &SpeechBuffer_154.get_or_init(|| unsafe { __static_init_SpeechBuffer_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeechBuffer_154_get_mut() -> &'static mut [*mut c_void; 2] {
    let cell = SpeechBuffer_154.get_or_init(|| unsafe { __static_init_SpeechBuffer_154() });
    &mut (*(cell as *const SpeechBuffer_154_SyncCell<[*mut c_void; 2]> as *mut SpeechBuffer_154_SyncCell<[*mut c_void; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeechRecord_155_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeechRecord_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeechRecord_155_SyncCell<T> {}
unsafe impl<T> Send for SpeechRecord_155_SyncCell<T> {}

unsafe fn __static_init_SpeechRecord_155() -> SpeechRecord_155_SyncCell<[VoxType; 2]> {
    SpeechRecord_155_SyncCell(unsafe {  [(0 as c_char); 2] 
    })
}

/// The static, initialised exactly once.
pub static SpeechRecord_155: std::sync::OnceLock<SpeechRecord_155_SyncCell<[VoxType; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeechRecord_155_get() -> &'static [VoxType; 2] {
    &SpeechRecord_155.get_or_init(|| unsafe { __static_init_SpeechRecord_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeechRecord_155_get_mut() -> &'static mut [VoxType; 2] {
    let cell = SpeechRecord_155.get_or_init(|| unsafe { __static_init_SpeechRecord_155() });
    &mut (*(cell as *const SpeechRecord_155_SyncCell<[VoxType; 2]> as *mut SpeechRecord_155_SyncCell<[VoxType; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterBuffer_156_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterBuffer_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterBuffer_156_SyncCell<T> {}
unsafe impl<T> Send for TheaterBuffer_156_SyncCell<T> {}

unsafe fn __static_init_TheaterBuffer_156() -> TheaterBuffer_156_SyncCell<*mut Buffer> {
    TheaterBuffer_156_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterBuffer_156: std::sync::OnceLock<TheaterBuffer_156_SyncCell<*mut Buffer>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterBuffer_156_get() -> &'static *mut Buffer {
    &TheaterBuffer_156.get_or_init(|| unsafe { __static_init_TheaterBuffer_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterBuffer_156_get_mut() -> &'static mut *mut Buffer {
    let cell = TheaterBuffer_156.get_or_init(|| unsafe { __static_init_TheaterBuffer_156() });
    &mut (*(cell as *const TheaterBuffer_156_SyncCell<*mut Buffer> as *mut TheaterBuffer_156_SyncCell<*mut Buffer>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpareTicks_157_SyncCell<T>(T);
impl<T> std::ops::Deref for SpareTicks_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpareTicks_157_SyncCell<T> {}
unsafe impl<T> Send for SpareTicks_157_SyncCell<T> {}

unsafe fn __static_init_SpareTicks_157() -> SpareTicks_157_SyncCell<i64> {
    SpareTicks_157_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static SpareTicks_157: std::sync::OnceLock<SpareTicks_157_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpareTicks_157_get() -> &'static i64 {
    &SpareTicks_157.get_or_init(|| unsafe { __static_init_SpareTicks_157() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpareTicks_157_get_mut() -> &'static mut i64 {
    let cell = SpareTicks_157.get_or_init(|| unsafe { __static_init_SpareTicks_157() });
    &mut (*(cell as *const SpareTicks_157_SyncCell<i64> as *mut SpareTicks_157_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PathCount_158_SyncCell<T>(T);
impl<T> std::ops::Deref for PathCount_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PathCount_158_SyncCell<T> {}
unsafe impl<T> Send for PathCount_158_SyncCell<T> {}

unsafe fn __static_init_PathCount_158() -> PathCount_158_SyncCell<i64> {
    PathCount_158_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static PathCount_158: std::sync::OnceLock<PathCount_158_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PathCount_158_get() -> &'static i64 {
    &PathCount_158.get_or_init(|| unsafe { __static_init_PathCount_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PathCount_158_get_mut() -> &'static mut i64 {
    let cell = PathCount_158.get_or_init(|| unsafe { __static_init_PathCount_158() });
    &mut (*(cell as *const PathCount_158_SyncCell<i64> as *mut PathCount_158_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellCount_159_SyncCell<T>(T);
impl<T> std::ops::Deref for CellCount_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellCount_159_SyncCell<T> {}
unsafe impl<T> Send for CellCount_159_SyncCell<T> {}

unsafe fn __static_init_CellCount_159() -> CellCount_159_SyncCell<i64> {
    CellCount_159_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static CellCount_159: std::sync::OnceLock<CellCount_159_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellCount_159_get() -> &'static i64 {
    &CellCount_159.get_or_init(|| unsafe { __static_init_CellCount_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellCount_159_get_mut() -> &'static mut i64 {
    let cell = CellCount_159.get_or_init(|| unsafe { __static_init_CellCount_159() });
    &mut (*(cell as *const CellCount_159_SyncCell<i64> as *mut CellCount_159_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TargetScan_160_SyncCell<T>(T);
impl<T> std::ops::Deref for TargetScan_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TargetScan_160_SyncCell<T> {}
unsafe impl<T> Send for TargetScan_160_SyncCell<T> {}

unsafe fn __static_init_TargetScan_160() -> TargetScan_160_SyncCell<i64> {
    TargetScan_160_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static TargetScan_160: std::sync::OnceLock<TargetScan_160_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TargetScan_160_get() -> &'static i64 {
    &TargetScan_160.get_or_init(|| unsafe { __static_init_TargetScan_160() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TargetScan_160_get_mut() -> &'static mut i64 {
    let cell = TargetScan_160.get_or_init(|| unsafe { __static_init_TargetScan_160() });
    &mut (*(cell as *const TargetScan_160_SyncCell<i64> as *mut TargetScan_160_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SidebarRedraws_161_SyncCell<T>(T);
impl<T> std::ops::Deref for SidebarRedraws_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SidebarRedraws_161_SyncCell<T> {}
unsafe impl<T> Send for SidebarRedraws_161_SyncCell<T> {}

unsafe fn __static_init_SidebarRedraws_161() -> SidebarRedraws_161_SyncCell<i64> {
    SidebarRedraws_161_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static SidebarRedraws_161: std::sync::OnceLock<SidebarRedraws_161_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SidebarRedraws_161_get() -> &'static i64 {
    &SidebarRedraws_161.get_or_init(|| unsafe { __static_init_SidebarRedraws_161() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SidebarRedraws_161_get_mut() -> &'static mut i64 {
    let cell = SidebarRedraws_161.get_or_init(|| unsafe { __static_init_SidebarRedraws_161() });
    &mut (*(cell as *const SidebarRedraws_161_SyncCell<i64> as *mut SidebarRedraws_161_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoArray_162_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoArray_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoArray_162_SyncCell<T> {}
unsafe impl<T> Send for MonoArray_162_SyncCell<T> {}

unsafe fn __static_init_MonoArray_162() -> MonoArray_162_SyncCell<[MonoClass; 4]> {
    MonoArray_162_SyncCell(unsafe { 
        std::array::from_fn::<_, 4, _>(|_| {
            let mut __v: MonoClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static MonoArray_162: std::sync::OnceLock<MonoArray_162_SyncCell<[MonoClass; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoArray_162_get() -> &'static [MonoClass; 4] {
    &MonoArray_162.get_or_init(|| unsafe { __static_init_MonoArray_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoArray_162_get_mut() -> &'static mut [MonoClass; 4] {
    let cell = MonoArray_162.get_or_init(|| unsafe { __static_init_MonoArray_162() });
    &mut (*(cell as *const MonoArray_162_SyncCell<[MonoClass; 4]> as *mut MonoArray_162_SyncCell<[MonoClass; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoPage_163_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoPage_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoPage_163_SyncCell<T> {}
unsafe impl<T> Send for MonoPage_163_SyncCell<T> {}

unsafe fn __static_init_MonoPage_163() -> MonoPage_163_SyncCell<DMonoType> {
    MonoPage_163_SyncCell(unsafe {  DMonoType_DMONO_STRESS 
    })
}

/// The static, initialised exactly once.
pub static MonoPage_163: std::sync::OnceLock<MonoPage_163_SyncCell<DMonoType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoPage_163_get() -> &'static DMonoType {
    &MonoPage_163.get_or_init(|| unsafe { __static_init_MonoPage_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoPage_163_get_mut() -> &'static mut DMonoType {
    let cell = MonoPage_163.get_or_init(|| unsafe { __static_init_MonoPage_163() });
    &mut (*(cell as *const MonoPage_163_SyncCell<DMonoType> as *mut MonoPage_163_SyncCell<DMonoType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterData_164_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterData_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterData_164_SyncCell<T> {}
unsafe impl<T> Send for TheaterData_164_SyncCell<T> {}

unsafe fn __static_init_TheaterData_164() -> TheaterData_164_SyncCell<*mut MFCD> {
    TheaterData_164_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterData_164: std::sync::OnceLock<TheaterData_164_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterData_164_get() -> &'static *mut MFCD {
    &TheaterData_164.get_or_init(|| unsafe { __static_init_TheaterData_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterData_164_get_mut() -> &'static mut *mut MFCD {
    let cell = TheaterData_164.get_or_init(|| unsafe { __static_init_TheaterData_164() });
    &mut (*(cell as *const TheaterData_164_SyncCell<*mut MFCD> as *mut TheaterData_164_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MoviesMix_165_SyncCell<T>(T);
impl<T> std::ops::Deref for MoviesMix_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MoviesMix_165_SyncCell<T> {}
unsafe impl<T> Send for MoviesMix_165_SyncCell<T> {}

unsafe fn __static_init_MoviesMix_165() -> MoviesMix_165_SyncCell<*mut MFCD> {
    MoviesMix_165_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MoviesMix_165: std::sync::OnceLock<MoviesMix_165_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MoviesMix_165_get() -> &'static *mut MFCD {
    &MoviesMix_165.get_or_init(|| unsafe { __static_init_MoviesMix_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MoviesMix_165_get_mut() -> &'static mut *mut MFCD {
    let cell = MoviesMix_165.get_or_init(|| unsafe { __static_init_MoviesMix_165() });
    &mut (*(cell as *const MoviesMix_165_SyncCell<*mut MFCD> as *mut MoviesMix_165_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GeneralMix_166_SyncCell<T>(T);
impl<T> std::ops::Deref for GeneralMix_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GeneralMix_166_SyncCell<T> {}
unsafe impl<T> Send for GeneralMix_166_SyncCell<T> {}

unsafe fn __static_init_GeneralMix_166() -> GeneralMix_166_SyncCell<*mut MFCD> {
    GeneralMix_166_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static GeneralMix_166: std::sync::OnceLock<GeneralMix_166_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GeneralMix_166_get() -> &'static *mut MFCD {
    &GeneralMix_166.get_or_init(|| unsafe { __static_init_GeneralMix_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GeneralMix_166_get_mut() -> &'static mut *mut MFCD {
    let cell = GeneralMix_166.get_or_init(|| unsafe { __static_init_GeneralMix_166() });
    &mut (*(cell as *const GeneralMix_166_SyncCell<*mut MFCD> as *mut GeneralMix_166_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreMix_167_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreMix_167_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreMix_167_SyncCell<T> {}
unsafe impl<T> Send for ScoreMix_167_SyncCell<T> {}

unsafe fn __static_init_ScoreMix_167() -> ScoreMix_167_SyncCell<*mut MFCD> {
    ScoreMix_167_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ScoreMix_167: std::sync::OnceLock<ScoreMix_167_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreMix_167_get() -> &'static *mut MFCD {
    &ScoreMix_167.get_or_init(|| unsafe { __static_init_ScoreMix_167() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreMix_167_get_mut() -> &'static mut *mut MFCD {
    let cell = ScoreMix_167.get_or_init(|| unsafe { __static_init_ScoreMix_167() });
    &mut (*(cell as *const ScoreMix_167_SyncCell<*mut MFCD> as *mut ScoreMix_167_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainMix_168_SyncCell<T>(T);
impl<T> std::ops::Deref for MainMix_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainMix_168_SyncCell<T> {}
unsafe impl<T> Send for MainMix_168_SyncCell<T> {}

unsafe fn __static_init_MainMix_168() -> MainMix_168_SyncCell<*mut MFCD> {
    MainMix_168_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MainMix_168: std::sync::OnceLock<MainMix_168_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainMix_168_get() -> &'static *mut MFCD {
    &MainMix_168.get_or_init(|| unsafe { __static_init_MainMix_168() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainMix_168_get_mut() -> &'static mut *mut MFCD {
    let cell = MainMix_168.get_or_init(|| unsafe { __static_init_MainMix_168() });
    &mut (*(cell as *const MainMix_168_SyncCell<*mut MFCD> as *mut MainMix_168_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ConquerMix_169_SyncCell<T>(T);
impl<T> std::ops::Deref for ConquerMix_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ConquerMix_169_SyncCell<T> {}
unsafe impl<T> Send for ConquerMix_169_SyncCell<T> {}

unsafe fn __static_init_ConquerMix_169() -> ConquerMix_169_SyncCell<*mut MFCD> {
    ConquerMix_169_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ConquerMix_169: std::sync::OnceLock<ConquerMix_169_SyncCell<*mut MFCD>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ConquerMix_169_get() -> &'static *mut MFCD {
    &ConquerMix_169.get_or_init(|| unsafe { __static_init_ConquerMix_169() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ConquerMix_169_get_mut() -> &'static mut *mut MFCD {
    let cell = ConquerMix_169.get_or_init(|| unsafe { __static_init_ConquerMix_169() });
    &mut (*(cell as *const ConquerMix_169_SyncCell<*mut MFCD> as *mut ConquerMix_169_SyncCell<*mut MFCD>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_170_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_170_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_170_SyncCell<T> {}
unsafe impl<T> Send for Options_170_SyncCell<T> {}

unsafe fn __static_init_Options_170() -> Options_170_SyncCell<GameOptionsClass> {
    Options_170_SyncCell(unsafe { 
        {
            let mut __v: GameOptionsClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Options_170: std::sync::OnceLock<Options_170_SyncCell<GameOptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_170_get() -> &'static GameOptionsClass {
    &Options_170.get_or_init(|| unsafe { __static_init_Options_170() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_170_get_mut() -> &'static mut GameOptionsClass {
    let cell = Options_170.get_or_init(|| unsafe { __static_init_Options_170() });
    &mut (*(cell as *const Options_170_SyncCell<GameOptionsClass> as *mut Options_170_SyncCell<GameOptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_171_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_171_SyncCell<T> {}
unsafe impl<T> Send for Logic_171_SyncCell<T> {}

unsafe fn __static_init_Logic_171() -> Logic_171_SyncCell<LogicClass> {
    Logic_171_SyncCell(unsafe { 
    {
        let mut __v: LogicClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Logic_171: std::sync::OnceLock<Logic_171_SyncCell<LogicClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_171_get() -> &'static LogicClass {
    &Logic_171.get_or_init(|| unsafe { __static_init_Logic_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_171_get_mut() -> &'static mut LogicClass {
    let cell = Logic_171.get_or_init(|| unsafe { __static_init_Logic_171() });
    &mut (*(cell as *const Logic_171_SyncCell<LogicClass> as *mut Logic_171_SyncCell<LogicClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_172_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_172_SyncCell<T> {}
unsafe impl<T> Send for Theme_172_SyncCell<T> {}

unsafe fn __static_init_Theme_172() -> Theme_172_SyncCell<ThemeClass> {
    Theme_172_SyncCell(unsafe { 
    {
        let mut __v: ThemeClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Theme_172: std::sync::OnceLock<Theme_172_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_172_get() -> &'static ThemeClass {
    &Theme_172.get_or_init(|| unsafe { __static_init_Theme_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_172_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_172.get_or_init(|| unsafe { __static_init_Theme_172() });
    &mut (*(cell as *const Theme_172_SyncCell<ThemeClass> as *mut Theme_172_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_173_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_173_SyncCell<T> {}
unsafe impl<T> Send for Map_173_SyncCell<T> {}

unsafe fn __static_init_Map_173() -> Map_173_SyncCell<MouseClass> {
    Map_173_SyncCell(unsafe { 
    {
        let mut __v: MouseClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_173: std::sync::OnceLock<Map_173_SyncCell<MouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_173_get() -> &'static MouseClass {
    &Map_173.get_or_init(|| unsafe { __static_init_Map_173() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_173_get_mut() -> &'static mut MouseClass {
    let cell = Map_173.get_or_init(|| unsafe { __static_init_Map_173() });
    &mut (*(cell as *const Map_173_SyncCell<MouseClass> as *mut Map_173_SyncCell<MouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Score_174_SyncCell<T>(T);
impl<T> std::ops::Deref for Score_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Score_174_SyncCell<T> {}
unsafe impl<T> Send for Score_174_SyncCell<T> {}

unsafe fn __static_init_Score_174() -> Score_174_SyncCell<ScoreClass> {
    Score_174_SyncCell(unsafe { 
    {
        let mut __v: ScoreClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Score_174: std::sync::OnceLock<Score_174_SyncCell<ScoreClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Score_174_get() -> &'static ScoreClass {
    &Score_174.get_or_init(|| unsafe { __static_init_Score_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Score_174_get_mut() -> &'static mut ScoreClass {
    let cell = Score_174.get_or_init(|| unsafe { __static_init_Score_174() });
    &mut (*(cell as *const Score_174_SyncCell<ScoreClass> as *mut Score_174_SyncCell<ScoreClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CreditDisplay_175_SyncCell<T>(T);
impl<T> std::ops::Deref for CreditDisplay_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CreditDisplay_175_SyncCell<T> {}
unsafe impl<T> Send for CreditDisplay_175_SyncCell<T> {}

unsafe fn __static_init_CreditDisplay_175() -> CreditDisplay_175_SyncCell<CreditClass> {
    CreditDisplay_175_SyncCell(unsafe { 
        {
            let mut __v: CreditClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CreditDisplay_175: std::sync::OnceLock<CreditDisplay_175_SyncCell<CreditClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CreditDisplay_175_get() -> &'static CreditClass {
    &CreditDisplay_175.get_or_init(|| unsafe { __static_init_CreditDisplay_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CreditDisplay_175_get_mut() -> &'static mut CreditClass {
    let cell = CreditDisplay_175.get_or_init(|| unsafe { __static_init_CreditDisplay_175() });
    &mut (*(cell as *const CreditDisplay_175_SyncCell<CreditClass> as *mut CreditDisplay_175_SyncCell<CreditClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_176_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_176_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_176_SyncCell<T> {}
unsafe impl<T> Send for Special_176_SyncCell<T> {}

unsafe fn __static_init_Special_176() -> Special_176_SyncCell<SpecialClass> {
    Special_176_SyncCell(unsafe { 
        {
            let mut __v: SpecialClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Special_176: std::sync::OnceLock<Special_176_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_176_get() -> &'static SpecialClass {
    &Special_176.get_or_init(|| unsafe { __static_init_Special_176() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_176_get_mut() -> &'static mut SpecialClass {
    let cell = Special_176.get_or_init(|| unsafe { __static_init_Special_176() });
    &mut (*(cell as *const Special_176_SyncCell<SpecialClass> as *mut Special_176_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PassedProximity_177_SyncCell<T>(T);
impl<T> std::ops::Deref for PassedProximity_177_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PassedProximity_177_SyncCell<T> {}
unsafe impl<T> Send for PassedProximity_177_SyncCell<T> {}

unsafe fn __static_init_PassedProximity_177() -> PassedProximity_177_SyncCell<bool> {
    PassedProximity_177_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PassedProximity_177: std::sync::OnceLock<PassedProximity_177_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PassedProximity_177_get() -> &'static bool {
    &PassedProximity_177.get_or_init(|| unsafe { __static_init_PassedProximity_177() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PassedProximity_177_get_mut() -> &'static mut bool {
    let cell = PassedProximity_177.get_or_init(|| unsafe { __static_init_PassedProximity_177() });
    &mut (*(cell as *const PassedProximity_177_SyncCell<bool> as *mut PassedProximity_177_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Whom_178_SyncCell<T>(T);
impl<T> std::ops::Deref for Whom_178_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Whom_178_SyncCell<T> {}
unsafe impl<T> Send for Whom_178_SyncCell<T> {}

unsafe fn __static_init_Whom_178() -> Whom_178_SyncCell<HousesType> {
    Whom_178_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static Whom_178: std::sync::OnceLock<Whom_178_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Whom_178_get() -> &'static HousesType {
    &Whom_178.get_or_init(|| unsafe { __static_init_Whom_178() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Whom_178_get_mut() -> &'static mut HousesType {
    let cell = Whom_178.get_or_init(|| unsafe { __static_init_Whom_178() });
    &mut (*(cell as *const Whom_178_SyncCell<HousesType> as *mut Whom_178_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_179_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_179_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_179_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_179() -> ScenarioInit_179_SyncCell<i32> {
    ScenarioInit_179_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_179: std::sync::OnceLock<ScenarioInit_179_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_179_get() -> &'static i32 {
    &ScenarioInit_179.get_or_init(|| unsafe { __static_init_ScenarioInit_179() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_179_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_179.get_or_init(|| unsafe { __static_init_ScenarioInit_179() });
    &mut (*(cell as *const ScenarioInit_179_SyncCell<i32> as *mut ScenarioInit_179_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialFlag_180_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialFlag_180_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialFlag_180_SyncCell<T> {}
unsafe impl<T> Send for SpecialFlag_180_SyncCell<T> {}

unsafe fn __static_init_SpecialFlag_180() -> SpecialFlag_180_SyncCell<bool> {
    SpecialFlag_180_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SpecialFlag_180: std::sync::OnceLock<SpecialFlag_180_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialFlag_180_get() -> &'static bool {
    &SpecialFlag_180.get_or_init(|| unsafe { __static_init_SpecialFlag_180() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialFlag_180_get_mut() -> &'static mut bool {
    let cell = SpecialFlag_180.get_or_init(|| unsafe { __static_init_SpecialFlag_180() });
    &mut (*(cell as *const SpecialFlag_180_SyncCell<bool> as *mut SpecialFlag_180_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_181_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_181_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_181_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_181_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_181() -> BuildLevel_181_SyncCell<i32> {
    BuildLevel_181_SyncCell(unsafe {  10 
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_181: std::sync::OnceLock<BuildLevel_181_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_181_get() -> &'static i32 {
    &BuildLevel_181.get_or_init(|| unsafe { __static_init_BuildLevel_181() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_181_get_mut() -> &'static mut i32 {
    let cell = BuildLevel_181.get_or_init(|| unsafe { __static_init_BuildLevel_181() });
    &mut (*(cell as *const BuildLevel_181_SyncCell<i32> as *mut BuildLevel_181_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SystemStrings_182_SyncCell<T>(T);
impl<T> std::ops::Deref for SystemStrings_182_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SystemStrings_182_SyncCell<T> {}
unsafe impl<T> Send for SystemStrings_182_SyncCell<T> {}

unsafe fn __static_init_SystemStrings_182() -> SystemStrings_182_SyncCell<*const c_char> {
    SystemStrings_182_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static SystemStrings_182: std::sync::OnceLock<SystemStrings_182_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SystemStrings_182_get() -> &'static *const c_char {
    &SystemStrings_182.get_or_init(|| unsafe { __static_init_SystemStrings_182() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SystemStrings_182_get_mut() -> &'static mut *const c_char {
    let cell = SystemStrings_182.get_or_init(|| unsafe { __static_init_SystemStrings_182() });
    &mut (*(cell as *const SystemStrings_182_SyncCell<*const c_char> as *mut SystemStrings_182_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DebugStrings_183_SyncCell<T>(T);
impl<T> std::ops::Deref for DebugStrings_183_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DebugStrings_183_SyncCell<T> {}
unsafe impl<T> Send for DebugStrings_183_SyncCell<T> {}

unsafe fn __static_init_DebugStrings_183() -> DebugStrings_183_SyncCell<*const c_char> {
    DebugStrings_183_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static DebugStrings_183: std::sync::OnceLock<DebugStrings_183_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DebugStrings_183_get() -> &'static *const c_char {
    &DebugStrings_183.get_or_init(|| unsafe { __static_init_DebugStrings_183() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DebugStrings_183_get_mut() -> &'static mut *const c_char {
    let cell = DebugStrings_183.get_or_init(|| unsafe { __static_init_DebugStrings_183() });
    &mut (*(cell as *const DebugStrings_183_SyncCell<*const c_char> as *mut DebugStrings_183_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_184_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_184_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_184_SyncCell<T> {}
unsafe impl<T> Send for GameActive_184_SyncCell<T> {}

unsafe fn __static_init_GameActive_184() -> GameActive_184_SyncCell<bool> {
    GameActive_184_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameActive_184: std::sync::OnceLock<GameActive_184_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_184_get() -> &'static bool {
    &GameActive_184.get_or_init(|| unsafe { __static_init_GameActive_184() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_184_get_mut() -> &'static mut bool {
    let cell = GameActive_184.get_or_init(|| unsafe { __static_init_GameActive_184() });
    &mut (*(cell as *const GameActive_184_SyncCell<bool> as *mut GameActive_184_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LParam_185_SyncCell<T>(T);
impl<T> std::ops::Deref for LParam_185_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LParam_185_SyncCell<T> {}
unsafe impl<T> Send for LParam_185_SyncCell<T> {}

unsafe fn __static_init_LParam_185() -> LParam_185_SyncCell<i64> {
    LParam_185_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static LParam_185: std::sync::OnceLock<LParam_185_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LParam_185_get() -> &'static i64 {
    &LParam_185.get_or_init(|| unsafe { __static_init_LParam_185() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LParam_185_get_mut() -> &'static mut i64 {
    let cell = LParam_185.get_or_init(|| unsafe { __static_init_LParam_185() });
    &mut (*(cell as *const LParam_185_SyncCell<i64> as *mut LParam_185_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Metal12FontPtr_186_SyncCell<T>(T);
impl<T> std::ops::Deref for Metal12FontPtr_186_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Metal12FontPtr_186_SyncCell<T> {}
unsafe impl<T> Send for Metal12FontPtr_186_SyncCell<T> {}

unsafe fn __static_init_Metal12FontPtr_186() -> Metal12FontPtr_186_SyncCell<*const c_void> {
    Metal12FontPtr_186_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Metal12FontPtr_186: std::sync::OnceLock<Metal12FontPtr_186_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Metal12FontPtr_186_get() -> &'static *const c_void {
    &Metal12FontPtr_186.get_or_init(|| unsafe { __static_init_Metal12FontPtr_186() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Metal12FontPtr_186_get_mut() -> &'static mut *const c_void {
    let cell = Metal12FontPtr_186.get_or_init(|| unsafe { __static_init_Metal12FontPtr_186() });
    &mut (*(cell as *const Metal12FontPtr_186_SyncCell<*const c_void> as *mut Metal12FontPtr_186_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapFontPtr_187_SyncCell<T>(T);
impl<T> std::ops::Deref for MapFontPtr_187_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapFontPtr_187_SyncCell<T> {}
unsafe impl<T> Send for MapFontPtr_187_SyncCell<T> {}

unsafe fn __static_init_MapFontPtr_187() -> MapFontPtr_187_SyncCell<*const c_void> {
    MapFontPtr_187_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static MapFontPtr_187: std::sync::OnceLock<MapFontPtr_187_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapFontPtr_187_get() -> &'static *const c_void {
    &MapFontPtr_187.get_or_init(|| unsafe { __static_init_MapFontPtr_187() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapFontPtr_187_get_mut() -> &'static mut *const c_void {
    let cell = MapFontPtr_187.get_or_init(|| unsafe { __static_init_MapFontPtr_187() });
    &mut (*(cell as *const MapFontPtr_187_SyncCell<*const c_void> as *mut MapFontPtr_187_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TypeFontPtr_188_SyncCell<T>(T);
impl<T> std::ops::Deref for TypeFontPtr_188_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TypeFontPtr_188_SyncCell<T> {}
unsafe impl<T> Send for TypeFontPtr_188_SyncCell<T> {}

unsafe fn __static_init_TypeFontPtr_188() -> TypeFontPtr_188_SyncCell<*const c_void> {
    TypeFontPtr_188_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static TypeFontPtr_188: std::sync::OnceLock<TypeFontPtr_188_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TypeFontPtr_188_get() -> &'static *const c_void {
    &TypeFontPtr_188.get_or_init(|| unsafe { __static_init_TypeFontPtr_188() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TypeFontPtr_188_get_mut() -> &'static mut *const c_void {
    let cell = TypeFontPtr_188.get_or_init(|| unsafe { __static_init_TypeFontPtr_188() });
    &mut (*(cell as *const TypeFontPtr_188_SyncCell<*const c_void> as *mut TypeFontPtr_188_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font3Ptr_189_SyncCell<T>(T);
impl<T> std::ops::Deref for Font3Ptr_189_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font3Ptr_189_SyncCell<T> {}
unsafe impl<T> Send for Font3Ptr_189_SyncCell<T> {}

unsafe fn __static_init_Font3Ptr_189() -> Font3Ptr_189_SyncCell<*const c_void> {
    Font3Ptr_189_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font3Ptr_189: std::sync::OnceLock<Font3Ptr_189_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font3Ptr_189_get() -> &'static *const c_void {
    &Font3Ptr_189.get_or_init(|| unsafe { __static_init_Font3Ptr_189() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font3Ptr_189_get_mut() -> &'static mut *const c_void {
    let cell = Font3Ptr_189.get_or_init(|| unsafe { __static_init_Font3Ptr_189() });
    &mut (*(cell as *const Font3Ptr_189_SyncCell<*const c_void> as *mut Font3Ptr_189_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font6Ptr_190_SyncCell<T>(T);
impl<T> std::ops::Deref for Font6Ptr_190_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font6Ptr_190_SyncCell<T> {}
unsafe impl<T> Send for Font6Ptr_190_SyncCell<T> {}

unsafe fn __static_init_Font6Ptr_190() -> Font6Ptr_190_SyncCell<*const c_void> {
    Font6Ptr_190_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font6Ptr_190: std::sync::OnceLock<Font6Ptr_190_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font6Ptr_190_get() -> &'static *const c_void {
    &Font6Ptr_190.get_or_init(|| unsafe { __static_init_Font6Ptr_190() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font6Ptr_190_get_mut() -> &'static mut *const c_void {
    let cell = Font6Ptr_190.get_or_init(|| unsafe { __static_init_Font6Ptr_190() });
    &mut (*(cell as *const Font6Ptr_190_SyncCell<*const c_void> as *mut Font6Ptr_190_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EditorFont_191_SyncCell<T>(T);
impl<T> std::ops::Deref for EditorFont_191_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EditorFont_191_SyncCell<T> {}
unsafe impl<T> Send for EditorFont_191_SyncCell<T> {}

unsafe fn __static_init_EditorFont_191() -> EditorFont_191_SyncCell<*const c_void> {
    EditorFont_191_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static EditorFont_191: std::sync::OnceLock<EditorFont_191_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EditorFont_191_get() -> &'static *const c_void {
    &EditorFont_191.get_or_init(|| unsafe { __static_init_EditorFont_191() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EditorFont_191_get_mut() -> &'static mut *const c_void {
    let cell = EditorFont_191.get_or_init(|| unsafe { __static_init_EditorFont_191() });
    &mut (*(cell as *const EditorFont_191_SyncCell<*const c_void> as *mut EditorFont_191_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font8Ptr_192_SyncCell<T>(T);
impl<T> std::ops::Deref for Font8Ptr_192_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font8Ptr_192_SyncCell<T> {}
unsafe impl<T> Send for Font8Ptr_192_SyncCell<T> {}

unsafe fn __static_init_Font8Ptr_192() -> Font8Ptr_192_SyncCell<*const c_void> {
    Font8Ptr_192_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font8Ptr_192: std::sync::OnceLock<Font8Ptr_192_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font8Ptr_192_get() -> &'static *const c_void {
    &Font8Ptr_192.get_or_init(|| unsafe { __static_init_Font8Ptr_192() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font8Ptr_192_get_mut() -> &'static mut *const c_void {
    let cell = Font8Ptr_192.get_or_init(|| unsafe { __static_init_Font8Ptr_192() });
    &mut (*(cell as *const Font8Ptr_192_SyncCell<*const c_void> as *mut Font8Ptr_192_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontLEDPtr_193_SyncCell<T>(T);
impl<T> std::ops::Deref for FontLEDPtr_193_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontLEDPtr_193_SyncCell<T> {}
unsafe impl<T> Send for FontLEDPtr_193_SyncCell<T> {}

unsafe fn __static_init_FontLEDPtr_193() -> FontLEDPtr_193_SyncCell<*const c_void> {
    FontLEDPtr_193_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static FontLEDPtr_193: std::sync::OnceLock<FontLEDPtr_193_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontLEDPtr_193_get() -> &'static *const c_void {
    &FontLEDPtr_193.get_or_init(|| unsafe { __static_init_FontLEDPtr_193() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontLEDPtr_193_get_mut() -> &'static mut *const c_void {
    let cell = FontLEDPtr_193.get_or_init(|| unsafe { __static_init_FontLEDPtr_193() });
    &mut (*(cell as *const FontLEDPtr_193_SyncCell<*const c_void> as *mut FontLEDPtr_193_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VCRFontPtr_194_SyncCell<T>(T);
impl<T> std::ops::Deref for VCRFontPtr_194_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VCRFontPtr_194_SyncCell<T> {}
unsafe impl<T> Send for VCRFontPtr_194_SyncCell<T> {}

unsafe fn __static_init_VCRFontPtr_194() -> VCRFontPtr_194_SyncCell<*const c_void> {
    VCRFontPtr_194_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static VCRFontPtr_194: std::sync::OnceLock<VCRFontPtr_194_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VCRFontPtr_194_get() -> &'static *const c_void {
    &VCRFontPtr_194.get_or_init(|| unsafe { __static_init_VCRFontPtr_194() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VCRFontPtr_194_get_mut() -> &'static mut *const c_void {
    let cell = VCRFontPtr_194.get_or_init(|| unsafe { __static_init_VCRFontPtr_194() });
    &mut (*(cell as *const VCRFontPtr_194_SyncCell<*const c_void> as *mut VCRFontPtr_194_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreFontPtr_195_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreFontPtr_195_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreFontPtr_195_SyncCell<T> {}
unsafe impl<T> Send for ScoreFontPtr_195_SyncCell<T> {}

unsafe fn __static_init_ScoreFontPtr_195() -> ScoreFontPtr_195_SyncCell<*const c_void> {
    ScoreFontPtr_195_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static ScoreFontPtr_195: std::sync::OnceLock<ScoreFontPtr_195_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreFontPtr_195_get() -> &'static *const c_void {
    &ScoreFontPtr_195.get_or_init(|| unsafe { __static_init_ScoreFontPtr_195() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreFontPtr_195_get_mut() -> &'static mut *const c_void {
    let cell = ScoreFontPtr_195.get_or_init(|| unsafe { __static_init_ScoreFontPtr_195() });
    &mut (*(cell as *const ScoreFontPtr_195_SyncCell<*const c_void> as *mut ScoreFontPtr_195_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GradFont6Ptr_196_SyncCell<T>(T);
impl<T> std::ops::Deref for GradFont6Ptr_196_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GradFont6Ptr_196_SyncCell<T> {}
unsafe impl<T> Send for GradFont6Ptr_196_SyncCell<T> {}

unsafe fn __static_init_GradFont6Ptr_196() -> GradFont6Ptr_196_SyncCell<*const c_void> {
    GradFont6Ptr_196_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static GradFont6Ptr_196: std::sync::OnceLock<GradFont6Ptr_196_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GradFont6Ptr_196_get() -> &'static *const c_void {
    &GradFont6Ptr_196.get_or_init(|| unsafe { __static_init_GradFont6Ptr_196() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GradFont6Ptr_196_get_mut() -> &'static mut *const c_void {
    let cell = GradFont6Ptr_196.get_or_init(|| unsafe { __static_init_GradFont6Ptr_196() });
    &mut (*(cell as *const GradFont6Ptr_196_SyncCell<*const c_void> as *mut GradFont6Ptr_196_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_197_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_197_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_197_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_197_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_197() -> PlayerPtr_197_SyncCell<*mut HouseClass> {
    PlayerPtr_197_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_197: std::sync::OnceLock<PlayerPtr_197_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_197_get() -> &'static *mut HouseClass {
    &PlayerPtr_197.get_or_init(|| unsafe { __static_init_PlayerPtr_197() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_197_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_197.get_or_init(|| unsafe { __static_init_PlayerPtr_197() });
    &mut (*(cell as *const PlayerPtr_197_SyncCell<*mut HouseClass> as *mut PlayerPtr_197_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CCPalette_198_SyncCell<T>(T);
impl<T> std::ops::Deref for CCPalette_198_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CCPalette_198_SyncCell<T> {}
unsafe impl<T> Send for CCPalette_198_SyncCell<T> {}

unsafe fn __static_init_CCPalette_198() -> CCPalette_198_SyncCell<PaletteClass> {
    CCPalette_198_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CCPalette_198: std::sync::OnceLock<CCPalette_198_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_198_get() -> &'static PaletteClass {
    &CCPalette_198.get_or_init(|| unsafe { __static_init_CCPalette_198() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_198_get_mut() -> &'static mut PaletteClass {
    let cell = CCPalette_198.get_or_init(|| unsafe { __static_init_CCPalette_198() });
    &mut (*(cell as *const CCPalette_198_SyncCell<PaletteClass> as *mut CCPalette_198_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_199_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_199_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_199_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_199_SyncCell<T> {}

unsafe fn __static_init_GamePalette_199() -> GamePalette_199_SyncCell<PaletteClass> {
    GamePalette_199_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GamePalette_199: std::sync::OnceLock<GamePalette_199_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_199_get() -> &'static PaletteClass {
    &GamePalette_199.get_or_init(|| unsafe { __static_init_GamePalette_199() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_199_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_199.get_or_init(|| unsafe { __static_init_GamePalette_199() });
    &mut (*(cell as *const GamePalette_199_SyncCell<PaletteClass> as *mut GamePalette_199_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlackPalette_200_SyncCell<T>(T);
impl<T> std::ops::Deref for BlackPalette_200_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlackPalette_200_SyncCell<T> {}
unsafe impl<T> Send for BlackPalette_200_SyncCell<T> {}

unsafe fn __static_init_BlackPalette_200() -> BlackPalette_200_SyncCell<PaletteClass> {
    BlackPalette_200_SyncCell(unsafe {
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            {
                let mut __tmp: RGBClass = std::mem::zeroed();
                RGBClass::construct_1(&raw mut __tmp, 0, 0, 0);
                PaletteClass::construct_1(&raw mut __v, &__tmp);
            }
            __v
        }
    })
}

/// The static, initialised exactly once.
pub static BlackPalette_200: std::sync::OnceLock<BlackPalette_200_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_200_get() -> &'static PaletteClass {
    &BlackPalette_200.get_or_init(|| unsafe { __static_init_BlackPalette_200() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_200_get_mut() -> &'static mut PaletteClass {
    let cell = BlackPalette_200.get_or_init(|| unsafe { __static_init_BlackPalette_200() });
    &mut (*(cell as *const BlackPalette_200_SyncCell<PaletteClass> as *mut BlackPalette_200_SyncCell<PaletteClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhitePalette_201_SyncCell<T>(T);
impl<T> std::ops::Deref for WhitePalette_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhitePalette_201_SyncCell<T> {}
unsafe impl<T> Send for WhitePalette_201_SyncCell<T> {}

unsafe fn __static_init_WhitePalette_201() -> WhitePalette_201_SyncCell<PaletteClass> {
    WhitePalette_201_SyncCell(unsafe {
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            {
                let mut __tmp: RGBClass = std::mem::zeroed();
                RGBClass::construct_1(
                    &raw mut __tmp,
                    (anon_36_MAX_VALUE as i32),
                    (anon_36_MAX_VALUE as i32),
                    (anon_36_MAX_VALUE as i32),
                );
                PaletteClass::construct_1(&raw mut __v, &__tmp);
            }
            __v
        }
    })
}

/// The static, initialised exactly once.
pub static WhitePalette_201: std::sync::OnceLock<WhitePalette_201_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_201_get() -> &'static PaletteClass {
    &WhitePalette_201.get_or_init(|| unsafe { __static_init_WhitePalette_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_201_get_mut() -> &'static mut PaletteClass {
    let cell = WhitePalette_201.get_or_init(|| unsafe { __static_init_WhitePalette_201() });
    &mut (*(cell as *const WhitePalette_201_SyncCell<PaletteClass> as *mut WhitePalette_201_SyncCell<PaletteClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalPalette_202_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalPalette_202_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalPalette_202_SyncCell<T> {}
unsafe impl<T> Send for OriginalPalette_202_SyncCell<T> {}

unsafe fn __static_init_OriginalPalette_202() -> OriginalPalette_202_SyncCell<PaletteClass> {
    OriginalPalette_202_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_202: std::sync::OnceLock<OriginalPalette_202_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_202_get() -> &'static PaletteClass {
    &OriginalPalette_202.get_or_init(|| unsafe { __static_init_OriginalPalette_202() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_202_get_mut() -> &'static mut PaletteClass {
    let cell = OriginalPalette_202.get_or_init(|| unsafe { __static_init_OriginalPalette_202() });
    &mut (*(cell as *const OriginalPalette_202_SyncCell<PaletteClass> as *mut OriginalPalette_202_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScorePalette_203_SyncCell<T>(T);
impl<T> std::ops::Deref for ScorePalette_203_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScorePalette_203_SyncCell<T> {}
unsafe impl<T> Send for ScorePalette_203_SyncCell<T> {}

unsafe fn __static_init_ScorePalette_203() -> ScorePalette_203_SyncCell<PaletteClass> {
    ScorePalette_203_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ScorePalette_203: std::sync::OnceLock<ScorePalette_203_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScorePalette_203_get() -> &'static PaletteClass {
    &ScorePalette_203.get_or_init(|| unsafe { __static_init_ScorePalette_203() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScorePalette_203_get_mut() -> &'static mut PaletteClass {
    let cell = ScorePalette_203.get_or_init(|| unsafe { __static_init_ScorePalette_203() });
    &mut (*(cell as *const ScorePalette_203_SyncCell<PaletteClass> as *mut ScorePalette_203_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OutList_204_SyncCell<T>(T);
impl<T> std::ops::Deref for OutList_204_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OutList_204_SyncCell<T> {}
unsafe impl<T> Send for OutList_204_SyncCell<T> {}

unsafe fn __static_init_OutList_204() -> OutList_204_SyncCell<QueueClass_EventClass__256_> {
    OutList_204_SyncCell(unsafe { 
        {
            let mut __v: QueueClass_EventClass__256_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OutList_204: std::sync::OnceLock<OutList_204_SyncCell<QueueClass_EventClass__256_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OutList_204_get() -> &'static QueueClass_EventClass__256_ {
    &OutList_204.get_or_init(|| unsafe { __static_init_OutList_204() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OutList_204_get_mut() -> &'static mut QueueClass_EventClass__256_ {
    let cell = OutList_204.get_or_init(|| unsafe { __static_init_OutList_204() });
    &mut (*(cell as *const OutList_204_SyncCell<QueueClass_EventClass__256_> as *mut OutList_204_SyncCell<QueueClass_EventClass__256_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DoList_205_SyncCell<T>(T);
impl<T> std::ops::Deref for DoList_205_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DoList_205_SyncCell<T> {}
unsafe impl<T> Send for DoList_205_SyncCell<T> {}

unsafe fn __static_init_DoList_205() -> DoList_205_SyncCell<QueueClass_EventClass__16384_> {
    DoList_205_SyncCell(unsafe { 
        {
            let mut __v: QueueClass_EventClass__16384_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static DoList_205: std::sync::OnceLock<DoList_205_SyncCell<QueueClass_EventClass__16384_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DoList_205_get() -> &'static QueueClass_EventClass__16384_ {
    &DoList_205.get_or_init(|| unsafe { __static_init_DoList_205() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DoList_205_get_mut() -> &'static mut QueueClass_EventClass__16384_ {
    let cell = DoList_205.get_or_init(|| unsafe { __static_init_DoList_205() });
    &mut (*(cell as *const DoList_205_SyncCell<QueueClass_EventClass__16384_> as *mut DoList_205_SyncCell<QueueClass_EventClass__16384_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTriggers_206_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTriggers_206_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTriggers_206_SyncCell<T> {}
unsafe impl<T> Send for HouseTriggers_206_SyncCell<T> {}

unsafe fn __static_init_HouseTriggers_206() -> HouseTriggers_206_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 20]> {
    HouseTriggers_206_SyncCell(unsafe { 
        std::array::from_fn::<_, 20, _>(|_| {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTriggers_206: std::sync::OnceLock<HouseTriggers_206_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 20]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTriggers_206_get() -> &'static [DynamicVectorClass_TriggerClass_ptr_; 20] {
    &HouseTriggers_206.get_or_init(|| unsafe { __static_init_HouseTriggers_206() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTriggers_206_get_mut() -> &'static mut [DynamicVectorClass_TriggerClass_ptr_; 20] {
    let cell = HouseTriggers_206.get_or_init(|| unsafe { __static_init_HouseTriggers_206() });
    &mut (*(cell as *const HouseTriggers_206_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 20]> as *mut HouseTriggers_206_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 20]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapTriggers_207_SyncCell<T>(T);
impl<T> std::ops::Deref for MapTriggers_207_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapTriggers_207_SyncCell<T> {}
unsafe impl<T> Send for MapTriggers_207_SyncCell<T> {}

unsafe fn __static_init_MapTriggers_207() -> MapTriggers_207_SyncCell<DynamicVectorClass_TriggerClass_ptr_> {
    MapTriggers_207_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static MapTriggers_207: std::sync::OnceLock<MapTriggers_207_SyncCell<DynamicVectorClass_TriggerClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapTriggers_207_get() -> &'static DynamicVectorClass_TriggerClass_ptr_ {
    &MapTriggers_207.get_or_init(|| unsafe { __static_init_MapTriggers_207() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapTriggers_207_get_mut() -> &'static mut DynamicVectorClass_TriggerClass_ptr_ {
    let cell = MapTriggers_207.get_or_init(|| unsafe { __static_init_MapTriggers_207() });
    &mut (*(cell as *const MapTriggers_207_SyncCell<DynamicVectorClass_TriggerClass_ptr_> as *mut MapTriggers_207_SyncCell<DynamicVectorClass_TriggerClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapTriggerID_208_SyncCell<T>(T);
impl<T> std::ops::Deref for MapTriggerID_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapTriggerID_208_SyncCell<T> {}
unsafe impl<T> Send for MapTriggerID_208_SyncCell<T> {}

unsafe fn __static_init_MapTriggerID_208() -> MapTriggerID_208_SyncCell<i32> {
    MapTriggerID_208_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MapTriggerID_208: std::sync::OnceLock<MapTriggerID_208_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapTriggerID_208_get() -> &'static i32 {
    &MapTriggerID_208.get_or_init(|| unsafe { __static_init_MapTriggerID_208() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapTriggerID_208_get_mut() -> &'static mut i32 {
    let cell = MapTriggerID_208.get_or_init(|| unsafe { __static_init_MapTriggerID_208() });
    &mut (*(cell as *const MapTriggerID_208_SyncCell<i32> as *mut MapTriggerID_208_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicTriggers_209_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicTriggers_209_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicTriggers_209_SyncCell<T> {}
unsafe impl<T> Send for LogicTriggers_209_SyncCell<T> {}

unsafe fn __static_init_LogicTriggers_209() -> LogicTriggers_209_SyncCell<DynamicVectorClass_TriggerClass_ptr_> {
    LogicTriggers_209_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LogicTriggers_209: std::sync::OnceLock<LogicTriggers_209_SyncCell<DynamicVectorClass_TriggerClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicTriggers_209_get() -> &'static DynamicVectorClass_TriggerClass_ptr_ {
    &LogicTriggers_209.get_or_init(|| unsafe { __static_init_LogicTriggers_209() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicTriggers_209_get_mut() -> &'static mut DynamicVectorClass_TriggerClass_ptr_ {
    let cell = LogicTriggers_209.get_or_init(|| unsafe { __static_init_LogicTriggers_209() });
    &mut (*(cell as *const LogicTriggers_209_SyncCell<DynamicVectorClass_TriggerClass_ptr_> as *mut LogicTriggers_209_SyncCell<DynamicVectorClass_TriggerClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicTriggerID_210_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicTriggerID_210_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicTriggerID_210_SyncCell<T> {}
unsafe impl<T> Send for LogicTriggerID_210_SyncCell<T> {}

unsafe fn __static_init_LogicTriggerID_210() -> LogicTriggerID_210_SyncCell<i32> {
    LogicTriggerID_210_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static LogicTriggerID_210: std::sync::OnceLock<LogicTriggerID_210_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicTriggerID_210_get() -> &'static i32 {
    &LogicTriggerID_210.get_or_init(|| unsafe { __static_init_LogicTriggerID_210() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicTriggerID_210_get_mut() -> &'static mut i32 {
    let cell = LogicTriggerID_210.get_or_init(|| unsafe { __static_init_LogicTriggerID_210() });
    &mut (*(cell as *const LogicTriggerID_210_SyncCell<i32> as *mut LogicTriggerID_210_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Base_211_SyncCell<T>(T);
impl<T> std::ops::Deref for Base_211_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Base_211_SyncCell<T> {}
unsafe impl<T> Send for Base_211_SyncCell<T> {}

unsafe fn __static_init_Base_211() -> Base_211_SyncCell<BaseClass> {
    Base_211_SyncCell(unsafe { 
    {
        let mut __v: BaseClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Base_211: std::sync::OnceLock<Base_211_SyncCell<BaseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Base_211_get() -> &'static BaseClass {
    &Base_211.get_or_init(|| unsafe { __static_init_Base_211() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Base_211_get_mut() -> &'static mut BaseClass {
    let cell = Base_211.get_or_init(|| unsafe { __static_init_Base_211() });
    &mut (*(cell as *const Base_211_SyncCell<BaseClass> as *mut Base_211_SyncCell<BaseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Carryover_212_SyncCell<T>(T);
impl<T> std::ops::Deref for Carryover_212_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Carryover_212_SyncCell<T> {}
unsafe impl<T> Send for Carryover_212_SyncCell<T> {}

unsafe fn __static_init_Carryover_212() -> Carryover_212_SyncCell<*mut CarryoverClass> {
    Carryover_212_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Carryover_212: std::sync::OnceLock<Carryover_212_SyncCell<*mut CarryoverClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Carryover_212_get() -> &'static *mut CarryoverClass {
    &Carryover_212.get_or_init(|| unsafe { __static_init_Carryover_212() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Carryover_212_get_mut() -> &'static mut *mut CarryoverClass {
    let cell = Carryover_212.get_or_init(|| unsafe { __static_init_Carryover_212() });
    &mut (*(cell as *const Carryover_212_SyncCell<*mut CarryoverClass> as *mut Carryover_212_SyncCell<*mut CarryoverClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioCRC_213_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioCRC_213_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioCRC_213_SyncCell<T> {}
unsafe impl<T> Send for ScenarioCRC_213_SyncCell<T> {}

unsafe fn __static_init_ScenarioCRC_213() -> ScenarioCRC_213_SyncCell<u64> {
    ScenarioCRC_213_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static ScenarioCRC_213: std::sync::OnceLock<ScenarioCRC_213_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioCRC_213_get() -> &'static u64 {
    &ScenarioCRC_213.get_or_init(|| unsafe { __static_init_ScenarioCRC_213() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioCRC_213_get_mut() -> &'static mut u64 {
    let cell = ScenarioCRC_213.get_or_init(|| unsafe { __static_init_ScenarioCRC_213() });
    &mut (*(cell as *const ScenarioCRC_213_SyncCell<u64> as *mut ScenarioCRC_213_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_214_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_214_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_214_SyncCell<T> {}
unsafe impl<T> Send for Session_214_SyncCell<T> {}

unsafe fn __static_init_Session_214() -> Session_214_SyncCell<SessionClass> {
    Session_214_SyncCell(unsafe { 
        {
            let mut __v: SessionClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Session_214: std::sync::OnceLock<Session_214_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_214_get() -> &'static SessionClass {
    &Session_214.get_or_init(|| unsafe { __static_init_Session_214() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_214_get_mut() -> &'static mut SessionClass {
    let cell = Session_214.get_or_init(|| unsafe { __static_init_Session_214() });
    &mut (*(cell as *const Session_214_SyncCell<SessionClass> as *mut Session_214_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewMaxAheadFrame1_215_SyncCell<T>(T);
impl<T> std::ops::Deref for NewMaxAheadFrame1_215_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewMaxAheadFrame1_215_SyncCell<T> {}
unsafe impl<T> Send for NewMaxAheadFrame1_215_SyncCell<T> {}

unsafe fn __static_init_NewMaxAheadFrame1_215() -> NewMaxAheadFrame1_215_SyncCell<i32> {
    NewMaxAheadFrame1_215_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static NewMaxAheadFrame1_215: std::sync::OnceLock<NewMaxAheadFrame1_215_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame1_215_get() -> &'static i32 {
    &NewMaxAheadFrame1_215.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame1_215() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame1_215_get_mut() -> &'static mut i32 {
    let cell = NewMaxAheadFrame1_215.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame1_215() });
    &mut (*(cell as *const NewMaxAheadFrame1_215_SyncCell<i32> as *mut NewMaxAheadFrame1_215_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewMaxAheadFrame2_216_SyncCell<T>(T);
impl<T> std::ops::Deref for NewMaxAheadFrame2_216_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewMaxAheadFrame2_216_SyncCell<T> {}
unsafe impl<T> Send for NewMaxAheadFrame2_216_SyncCell<T> {}

unsafe fn __static_init_NewMaxAheadFrame2_216() -> NewMaxAheadFrame2_216_SyncCell<i32> {
    NewMaxAheadFrame2_216_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static NewMaxAheadFrame2_216: std::sync::OnceLock<NewMaxAheadFrame2_216_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame2_216_get() -> &'static i32 {
    &NewMaxAheadFrame2_216.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame2_216() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame2_216_get_mut() -> &'static mut i32 {
    let cell = NewMaxAheadFrame2_216.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame2_216() });
    &mut (*(cell as *const NewMaxAheadFrame2_216_SyncCell<i32> as *mut NewMaxAheadFrame2_216_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct bAftermathMultiplayer_217_SyncCell<T>(T);
impl<T> std::ops::Deref for bAftermathMultiplayer_217_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for bAftermathMultiplayer_217_SyncCell<T> {}
unsafe impl<T> Send for bAftermathMultiplayer_217_SyncCell<T> {}

unsafe fn __static_init_bAftermathMultiplayer_217() -> bAftermathMultiplayer_217_SyncCell<bool> {
    bAftermathMultiplayer_217_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static bAftermathMultiplayer_217: std::sync::OnceLock<bAftermathMultiplayer_217_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn bAftermathMultiplayer_217_get() -> &'static bool {
    &bAftermathMultiplayer_217.get_or_init(|| unsafe { __static_init_bAftermathMultiplayer_217() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn bAftermathMultiplayer_217_get_mut() -> &'static mut bool {
    let cell = bAftermathMultiplayer_217.get_or_init(|| unsafe { __static_init_bAftermathMultiplayer_217() });
    &mut (*(cell as *const bAftermathMultiplayer_217_SyncCell<bool> as *mut bAftermathMultiplayer_217_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ipx_218_SyncCell<T>(T);
impl<T> std::ops::Deref for Ipx_218_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ipx_218_SyncCell<T> {}
unsafe impl<T> Send for Ipx_218_SyncCell<T> {}

unsafe fn __static_init_Ipx_218() -> Ipx_218_SyncCell<IPXManagerClass> {
    Ipx_218_SyncCell(unsafe { 
        {
            let mut __v: IPXManagerClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Ipx_218: std::sync::OnceLock<Ipx_218_SyncCell<IPXManagerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ipx_218_get() -> &'static IPXManagerClass {
    &Ipx_218.get_or_init(|| unsafe { __static_init_Ipx_218() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ipx_218_get_mut() -> &'static mut IPXManagerClass {
    let cell = Ipx_218.get_or_init(|| unsafe { __static_init_Ipx_218() });
    &mut (*(cell as *const Ipx_218_SyncCell<IPXManagerClass> as *mut Ipx_218_SyncCell<IPXManagerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Seed_219_SyncCell<T>(T);
impl<T> std::ops::Deref for Seed_219_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Seed_219_SyncCell<T> {}
unsafe impl<T> Send for Seed_219_SyncCell<T> {}

unsafe fn __static_init_Seed_219() -> Seed_219_SyncCell<i32> {
    Seed_219_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Seed_219: std::sync::OnceLock<Seed_219_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Seed_219_get() -> &'static i32 {
    &Seed_219.get_or_init(|| unsafe { __static_init_Seed_219() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Seed_219_get_mut() -> &'static mut i32 {
    let cell = Seed_219.get_or_init(|| unsafe { __static_init_Seed_219() });
    &mut (*(cell as *const Seed_219_SyncCell<i32> as *mut Seed_219_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CustomSeed_220_SyncCell<T>(T);
impl<T> std::ops::Deref for CustomSeed_220_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CustomSeed_220_SyncCell<T> {}
unsafe impl<T> Send for CustomSeed_220_SyncCell<T> {}

unsafe fn __static_init_CustomSeed_220() -> CustomSeed_220_SyncCell<i32> {
    CustomSeed_220_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CustomSeed_220: std::sync::OnceLock<CustomSeed_220_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CustomSeed_220_get() -> &'static i32 {
    &CustomSeed_220.get_or_init(|| unsafe { __static_init_CustomSeed_220() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CustomSeed_220_get_mut() -> &'static mut i32 {
    let cell = CustomSeed_220.get_or_init(|| unsafe { __static_init_CustomSeed_220() });
    &mut (*(cell as *const CustomSeed_220_SyncCell<i32> as *mut CustomSeed_220_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_221_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_221_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_221_SyncCell<T> {}
unsafe impl<T> Send for WindowList_221_SyncCell<T> {}

unsafe fn __static_init_WindowList_221() -> WindowList_221_SyncCell<[[i32; 9]; 9]> {
    WindowList_221_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static WindowList_221: std::sync::OnceLock<WindowList_221_SyncCell<[[i32; 9]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_221_get() -> &'static [[i32; 9]; 9] {
    &WindowList_221.get_or_init(|| unsafe { __static_init_WindowList_221() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_221_get_mut() -> &'static mut [[i32; 9]; 9] {
    let cell = WindowList_221.get_or_init(|| unsafe { __static_init_WindowList_221() });
    &mut (*(cell as *const WindowList_221_SyncCell<[[i32; 9]; 9]> as *mut WindowList_221_SyncCell<[[i32; 9]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MenuList_222_SyncCell<T>(T);
impl<T> std::ops::Deref for MenuList_222_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MenuList_222_SyncCell<T> {}
unsafe impl<T> Send for MenuList_222_SyncCell<T> {}

unsafe fn __static_init_MenuList_222() -> MenuList_222_SyncCell<[[i32; 8]; 1]> {
    MenuList_222_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static MenuList_222: std::sync::OnceLock<MenuList_222_SyncCell<[[i32; 8]; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MenuList_222_get() -> &'static [[i32; 8]; 1] {
    &MenuList_222.get_or_init(|| unsafe { __static_init_MenuList_222() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MenuList_222_get_mut() -> &'static mut [[i32; 8]; 1] {
    let cell = MenuList_222.get_or_init(|| unsafe { __static_init_MenuList_222() });
    &mut (*(cell as *const MenuList_222_SyncCell<[[i32; 8]; 1]> as *mut MenuList_222_SyncCell<[[i32; 8]; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_223_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_223_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_223_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_223_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_223() -> VisiblePage_223_SyncCell<GraphicBufferClass> {
    VisiblePage_223_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VisiblePage_223: std::sync::OnceLock<VisiblePage_223_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_223_get() -> &'static GraphicBufferClass {
    &VisiblePage_223.get_or_init(|| unsafe { __static_init_VisiblePage_223() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_223_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_223.get_or_init(|| unsafe { __static_init_VisiblePage_223() });
    &mut (*(cell as *const VisiblePage_223_SyncCell<GraphicBufferClass> as *mut VisiblePage_223_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_224_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_224_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_224_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_224_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_224() -> HiddenPage_224_SyncCell<GraphicBufferClass> {
    HiddenPage_224_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HiddenPage_224: std::sync::OnceLock<HiddenPage_224_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_224_get() -> &'static GraphicBufferClass {
    &HiddenPage_224.get_or_init(|| unsafe { __static_init_HiddenPage_224() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_224_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_224.get_or_init(|| unsafe { __static_init_HiddenPage_224() });
    &mut (*(cell as *const HiddenPage_224_SyncCell<GraphicBufferClass> as *mut HiddenPage_224_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_225_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_225_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_225_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_225_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_225() -> SeenBuff_225_SyncCell<GraphicViewPortClass> {
    SeenBuff_225_SyncCell(unsafe { 
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();
            GraphicViewPortClass::construct_1(
                &raw mut __v,
                (&raw mut (*VisiblePage_223_get_mut())
                    as *mut GraphicBufferClass),
                0,
                0,
                3072,
                3072,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_225: std::sync::OnceLock<SeenBuff_225_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_225_get() -> &'static GraphicViewPortClass {
    &SeenBuff_225.get_or_init(|| unsafe { __static_init_SeenBuff_225() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_225_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_225.get_or_init(|| unsafe { __static_init_SeenBuff_225() });
    &mut (*(cell as *const SeenBuff_225_SyncCell<GraphicViewPortClass> as *mut SeenBuff_225_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_226_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_226_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_226_SyncCell<T> {}
unsafe impl<T> Send for HidPage_226_SyncCell<T> {}

unsafe fn __static_init_HidPage_226() -> HidPage_226_SyncCell<GraphicViewPortClass> {
    HidPage_226_SyncCell(unsafe { 
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();
            GraphicViewPortClass::construct_1(
                &raw mut __v,
                (&raw mut (*HiddenPage_224_get_mut())
                    as *mut GraphicBufferClass),
                0,
                0,
                3072,
                3072,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_226: std::sync::OnceLock<HidPage_226_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_226_get() -> &'static GraphicViewPortClass {
    &HidPage_226.get_or_init(|| unsafe { __static_init_HidPage_226() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_226_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = HidPage_226.get_or_init(|| unsafe { __static_init_HidPage_226() });
    &mut (*(cell as *const HidPage_226_SyncCell<GraphicViewPortClass> as *mut HidPage_226_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundOn_227_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundOn_227_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundOn_227_SyncCell<T> {}
unsafe impl<T> Send for SoundOn_227_SyncCell<T> {}

unsafe fn __static_init_SoundOn_227() -> SoundOn_227_SyncCell<i32> {
    SoundOn_227_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static SoundOn_227: std::sync::OnceLock<SoundOn_227_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundOn_227_get() -> &'static i32 {
    &SoundOn_227.get_or_init(|| unsafe { __static_init_SoundOn_227() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundOn_227_get_mut() -> &'static mut i32 {
    let cell = SoundOn_227.get_or_init(|| unsafe { __static_init_SoundOn_227() });
    &mut (*(cell as *const SoundOn_227_SyncCell<i32> as *mut SoundOn_227_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FrameTimer_228_SyncCell<T>(T);
impl<T> std::ops::Deref for FrameTimer_228_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FrameTimer_228_SyncCell<T> {}
unsafe impl<T> Send for FrameTimer_228_SyncCell<T> {}

unsafe fn __static_init_FrameTimer_228() -> FrameTimer_228_SyncCell<CDTimerClass_SystemTimerClass_> {
    FrameTimer_228_SyncCell(unsafe { 
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static FrameTimer_228: std::sync::OnceLock<FrameTimer_228_SyncCell<CDTimerClass_SystemTimerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FrameTimer_228_get() -> &'static CDTimerClass_SystemTimerClass_ {
    &FrameTimer_228.get_or_init(|| unsafe { __static_init_FrameTimer_228() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FrameTimer_228_get_mut() -> &'static mut CDTimerClass_SystemTimerClass_ {
    let cell = FrameTimer_228.get_or_init(|| unsafe { __static_init_FrameTimer_228() });
    &mut (*(cell as *const FrameTimer_228_SyncCell<CDTimerClass_SystemTimerClass_> as *mut FrameTimer_228_SyncCell<CDTimerClass_SystemTimerClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountDownTimer_229_SyncCell<T>(T);
impl<T> std::ops::Deref for CountDownTimer_229_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountDownTimer_229_SyncCell<T> {}
unsafe impl<T> Send for CountDownTimer_229_SyncCell<T> {}

unsafe fn __static_init_CountDownTimer_229() -> CountDownTimer_229_SyncCell<CDTimerClass_SystemTimerClass_> {
    CountDownTimer_229_SyncCell(unsafe { 
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CountDownTimer_229: std::sync::OnceLock<CountDownTimer_229_SyncCell<CDTimerClass_SystemTimerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountDownTimer_229_get() -> &'static CDTimerClass_SystemTimerClass_ {
    &CountDownTimer_229.get_or_init(|| unsafe { __static_init_CountDownTimer_229() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountDownTimer_229_get_mut() -> &'static mut CDTimerClass_SystemTimerClass_ {
    let cell = CountDownTimer_229.get_or_init(|| unsafe { __static_init_CountDownTimer_229() });
    &mut (*(cell as *const CountDownTimer_229_SyncCell<CDTimerClass_SystemTimerClass_> as *mut CountDownTimer_229_SyncCell<CDTimerClass_SystemTimerClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewConfig_230_SyncCell<T>(T);
impl<T> std::ops::Deref for NewConfig_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewConfig_230_SyncCell<T> {}
unsafe impl<T> Send for NewConfig_230_SyncCell<T> {}

unsafe fn __static_init_NewConfig_230() -> NewConfig_230_SyncCell<NewConfigType> {
    NewConfig_230_SyncCell(unsafe {  <NewConfigType>::default() 
    })
}

/// The static, initialised exactly once.
pub static NewConfig_230: std::sync::OnceLock<NewConfig_230_SyncCell<NewConfigType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewConfig_230_get() -> &'static NewConfigType {
    &NewConfig_230.get_or_init(|| unsafe { __static_init_NewConfig_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewConfig_230_get_mut() -> &'static mut NewConfigType {
    let cell = NewConfig_230.get_or_init(|| unsafe { __static_init_NewConfig_230() });
    &mut (*(cell as *const NewConfig_230_SyncCell<NewConfigType> as *mut NewConfig_230_SyncCell<NewConfigType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_231_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_231_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_231_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_231_SyncCell<T> {}

unsafe fn __static_init_LastTheater_231() -> LastTheater_231_SyncCell<TheaterType> {
    LastTheater_231_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_231: std::sync::OnceLock<LastTheater_231_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_231_get() -> &'static TheaterType {
    &LastTheater_231.get_or_init(|| unsafe { __static_init_LastTheater_231() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_231_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_231.get_or_init(|| unsafe { __static_init_LastTheater_231() });
    &mut (*(cell as *const LastTheater_231_SyncCell<TheaterType> as *mut LastTheater_231_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialDialog_232_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialDialog_232_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialDialog_232_SyncCell<T> {}
unsafe impl<T> Send for SpecialDialog_232_SyncCell<T> {}

unsafe fn __static_init_SpecialDialog_232() -> SpecialDialog_232_SyncCell<SpecialDialogType> {
    SpecialDialog_232_SyncCell(unsafe {  SpecialDialogType_SDLG_NONE 
    })
}

/// The static, initialised exactly once.
pub static SpecialDialog_232: std::sync::OnceLock<SpecialDialog_232_SyncCell<SpecialDialogType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialDialog_232_get() -> &'static SpecialDialogType {
    &SpecialDialog_232.get_or_init(|| unsafe { __static_init_SpecialDialog_232() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialDialog_232_get_mut() -> &'static mut SpecialDialogType {
    let cell = SpecialDialog_232.get_or_init(|| unsafe { __static_init_SpecialDialog_232() });
    &mut (*(cell as *const SpecialDialog_232_SyncCell<SpecialDialogType> as *mut SpecialDialog_232_SyncCell<SpecialDialogType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RequiredCD_233_SyncCell<T>(T);
impl<T> std::ops::Deref for RequiredCD_233_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RequiredCD_233_SyncCell<T> {}
unsafe impl<T> Send for RequiredCD_233_SyncCell<T> {}

unsafe fn __static_init_RequiredCD_233() -> RequiredCD_233_SyncCell<i32> {
    RequiredCD_233_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static RequiredCD_233: std::sync::OnceLock<RequiredCD_233_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_233_get() -> &'static i32 {
    &RequiredCD_233.get_or_init(|| unsafe { __static_init_RequiredCD_233() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_233_get_mut() -> &'static mut i32 {
    let cell = RequiredCD_233.get_or_init(|| unsafe { __static_init_RequiredCD_233() });
    &mut (*(cell as *const RequiredCD_233_SyncCell<i32> as *mut RequiredCD_233_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentCD_234_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentCD_234_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentCD_234_SyncCell<T> {}
unsafe impl<T> Send for CurrentCD_234_SyncCell<T> {}

unsafe fn __static_init_CurrentCD_234() -> CurrentCD_234_SyncCell<i32> {
    CurrentCD_234_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static CurrentCD_234: std::sync::OnceLock<CurrentCD_234_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentCD_234_get() -> &'static i32 {
    &CurrentCD_234.get_or_init(|| unsafe { __static_init_CurrentCD_234() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentCD_234_get_mut() -> &'static mut i32 {
    let cell = CurrentCD_234.get_or_init(|| unsafe { __static_init_CurrentCD_234() });
    &mut (*(cell as *const CurrentCD_234_SyncCell<i32> as *mut CurrentCD_234_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseInstalled_235_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseInstalled_235_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseInstalled_235_SyncCell<T> {}
unsafe impl<T> Send for MouseInstalled_235_SyncCell<T> {}

unsafe fn __static_init_MouseInstalled_235() -> MouseInstalled_235_SyncCell<i32> {
    MouseInstalled_235_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MouseInstalled_235: std::sync::OnceLock<MouseInstalled_235_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseInstalled_235_get() -> &'static i32 {
    &MouseInstalled_235.get_or_init(|| unsafe { __static_init_MouseInstalled_235() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseInstalled_235_get_mut() -> &'static mut i32 {
    let cell = MouseInstalled_235.get_or_init(|| unsafe { __static_init_MouseInstalled_235() });
    &mut (*(cell as *const MouseInstalled_235_SyncCell<i32> as *mut MouseInstalled_235_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogLevel_236_SyncCell<T>(T);
impl<T> std::ops::Deref for LogLevel_236_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogLevel_236_SyncCell<T> {}
unsafe impl<T> Send for LogLevel_236_SyncCell<T> {}

unsafe fn __static_init_LogLevel_236() -> LogLevel_236_SyncCell<i32> {
    LogLevel_236_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static LogLevel_236: std::sync::OnceLock<LogLevel_236_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogLevel_236_get() -> &'static i32 {
    &LogLevel_236.get_or_init(|| unsafe { __static_init_LogLevel_236() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogLevel_236_get_mut() -> &'static mut i32 {
    let cell = LogLevel_236.get_or_init(|| unsafe { __static_init_LogLevel_236() });
    &mut (*(cell as *const LogLevel_236_SyncCell<i32> as *mut LogLevel_236_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogLevelTime_237_SyncCell<T>(T);
impl<T> std::ops::Deref for LogLevelTime_237_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogLevelTime_237_SyncCell<T> {}
unsafe impl<T> Send for LogLevelTime_237_SyncCell<T> {}

unsafe fn __static_init_LogLevelTime_237() -> LogLevelTime_237_SyncCell<[u64; 10]> {
    LogLevelTime_237_SyncCell(unsafe {  [0_u64; 10] 
    })
}

/// The static, initialised exactly once.
pub static LogLevelTime_237: std::sync::OnceLock<LogLevelTime_237_SyncCell<[u64; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogLevelTime_237_get() -> &'static [u64; 10] {
    &LogLevelTime_237.get_or_init(|| unsafe { __static_init_LogLevelTime_237() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogLevelTime_237_get_mut() -> &'static mut [u64; 10] {
    let cell = LogLevelTime_237.get_or_init(|| unsafe { __static_init_LogLevelTime_237() });
    &mut (*(cell as *const LogLevelTime_237_SyncCell<[u64; 10]> as *mut LogLevelTime_237_SyncCell<[u64; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogLastTime_238_SyncCell<T>(T);
impl<T> std::ops::Deref for LogLastTime_238_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogLastTime_238_SyncCell<T> {}
unsafe impl<T> Send for LogLastTime_238_SyncCell<T> {}

unsafe fn __static_init_LogLastTime_238() -> LogLastTime_238_SyncCell<u64> {
    LogLastTime_238_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static LogLastTime_238: std::sync::OnceLock<LogLastTime_238_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogLastTime_238_get() -> &'static u64 {
    &LogLastTime_238.get_or_init(|| unsafe { __static_init_LogLastTime_238() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogLastTime_238_get_mut() -> &'static mut u64 {
    let cell = LogLastTime_238.get_or_init(|| unsafe { __static_init_LogLastTime_238() });
    &mut (*(cell as *const LogLastTime_238_SyncCell<u64> as *mut LogLastTime_238_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogDump_Print_239_SyncCell<T>(T);
impl<T> std::ops::Deref for LogDump_Print_239_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogDump_Print_239_SyncCell<T> {}
unsafe impl<T> Send for LogDump_Print_239_SyncCell<T> {}

unsafe fn __static_init_LogDump_Print_239() -> LogDump_Print_239_SyncCell<bool> {
    LogDump_Print_239_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static LogDump_Print_239: std::sync::OnceLock<LogDump_Print_239_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogDump_Print_239_get() -> &'static bool {
    &LogDump_Print_239.get_or_init(|| unsafe { __static_init_LogDump_Print_239() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogDump_Print_239_get_mut() -> &'static mut bool {
    let cell = LogDump_Print_239.get_or_init(|| unsafe { __static_init_LogDump_Print_239() });
    &mut (*(cell as *const LogDump_Print_239_SyncCell<bool> as *mut LogDump_Print_239_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TickCount_240_SyncCell<T>(T);
impl<T> std::ops::Deref for TickCount_240_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TickCount_240_SyncCell<T> {}
unsafe impl<T> Send for TickCount_240_SyncCell<T> {}

unsafe fn __static_init_TickCount_240() -> TickCount_240_SyncCell<TTimerClass_SystemTimerClass_> {
    TickCount_240_SyncCell(unsafe { 
        {
            let mut __v: TTimerClass_SystemTimerClass_ =
                std::mem::zeroed();
            TTimerClass_SystemTimerClass_::construct_1(&raw mut __v, 0);
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TickCount_240: std::sync::OnceLock<TickCount_240_SyncCell<TTimerClass_SystemTimerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_240_get() -> &'static TTimerClass_SystemTimerClass_ {
    &TickCount_240.get_or_init(|| unsafe { __static_init_TickCount_240() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_240_get_mut() -> &'static mut TTimerClass_SystemTimerClass_ {
    let cell = TickCount_240.get_or_init(|| unsafe { __static_init_TickCount_240() });
    &mut (*(cell as *const TickCount_240_SyncCell<TTimerClass_SystemTimerClass_> as *mut TickCount_240_SyncCell<TTimerClass_SystemTimerClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InDebugger_241_SyncCell<T>(T);
impl<T> std::ops::Deref for InDebugger_241_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InDebugger_241_SyncCell<T> {}
unsafe impl<T> Send for InDebugger_241_SyncCell<T> {}

unsafe fn __static_init_InDebugger_241() -> InDebugger_241_SyncCell<bool> {
    InDebugger_241_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static InDebugger_241: std::sync::OnceLock<InDebugger_241_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InDebugger_241_get() -> &'static bool {
    &InDebugger_241.get_or_init(|| unsafe { __static_init_InDebugger_241() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InDebugger_241_get_mut() -> &'static mut bool {
    let cell = InDebugger_241.get_or_init(|| unsafe { __static_init_InDebugger_241() });
    &mut (*(cell as *const InDebugger_241_SyncCell<bool> as *mut InDebugger_241_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReadyToQuit_242_SyncCell<T>(T);
impl<T> std::ops::Deref for ReadyToQuit_242_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReadyToQuit_242_SyncCell<T> {}
unsafe impl<T> Send for ReadyToQuit_242_SyncCell<T> {}

unsafe fn __static_init_ReadyToQuit_242() -> ReadyToQuit_242_SyncCell<i32> {
    ReadyToQuit_242_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ReadyToQuit_242: std::sync::OnceLock<ReadyToQuit_242_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReadyToQuit_242_get() -> &'static i32 {
    &ReadyToQuit_242.get_or_init(|| unsafe { __static_init_ReadyToQuit_242() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReadyToQuit_242_get_mut() -> &'static mut i32 {
    let cell = ReadyToQuit_242.get_or_init(|| unsafe { __static_init_ReadyToQuit_242() });
    &mut (*(cell as *const ReadyToQuit_242_SyncCell<i32> as *mut ReadyToQuit_242_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitBuildPenalty_243_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitBuildPenalty_243_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitBuildPenalty_243_SyncCell<T> {}
unsafe impl<T> Send for UnitBuildPenalty_243_SyncCell<T> {}

unsafe fn __static_init_UnitBuildPenalty_243() -> UnitBuildPenalty_243_SyncCell<i32> {
    UnitBuildPenalty_243_SyncCell(unsafe {  100 
    })
}

/// The static, initialised exactly once.
pub static UnitBuildPenalty_243: std::sync::OnceLock<UnitBuildPenalty_243_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitBuildPenalty_243_get() -> &'static i32 {
    &UnitBuildPenalty_243.get_or_init(|| unsafe { __static_init_UnitBuildPenalty_243() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitBuildPenalty_243_get_mut() -> &'static mut i32 {
    let cell = UnitBuildPenalty_243.get_or_init(|| unsafe { __static_init_UnitBuildPenalty_243() });
    &mut (*(cell as *const UnitBuildPenalty_243_SyncCell<i32> as *mut UnitBuildPenalty_243_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct bAutoSonarPulse_244_SyncCell<T>(T);
impl<T> std::ops::Deref for bAutoSonarPulse_244_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for bAutoSonarPulse_244_SyncCell<T> {}
unsafe impl<T> Send for bAutoSonarPulse_244_SyncCell<T> {}

unsafe fn __static_init_bAutoSonarPulse_244() -> bAutoSonarPulse_244_SyncCell<bool> {
    bAutoSonarPulse_244_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static bAutoSonarPulse_244: std::sync::OnceLock<bAutoSonarPulse_244_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn bAutoSonarPulse_244_get() -> &'static bool {
    &bAutoSonarPulse_244.get_or_init(|| unsafe { __static_init_bAutoSonarPulse_244() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn bAutoSonarPulse_244_get_mut() -> &'static mut bool {
    let cell = bAutoSonarPulse_244.get_or_init(|| unsafe { __static_init_bAutoSonarPulse_244() });
    &mut (*(cell as *const bAutoSonarPulse_244_SyncCell<bool> as *mut bAutoSonarPulse_244_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MMXAvailable_245_SyncCell<T>(T);
impl<T> std::ops::Deref for MMXAvailable_245_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MMXAvailable_245_SyncCell<T> {}
unsafe impl<T> Send for MMXAvailable_245_SyncCell<T> {}

unsafe fn __static_init_MMXAvailable_245() -> MMXAvailable_245_SyncCell<bool> {
    MMXAvailable_245_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static MMXAvailable_245: std::sync::OnceLock<MMXAvailable_245_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MMXAvailable_245_get() -> &'static bool {
    &MMXAvailable_245.get_or_init(|| unsafe { __static_init_MMXAvailable_245() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MMXAvailable_245_get_mut() -> &'static mut bool {
    let cell = MMXAvailable_245.get_or_init(|| unsafe { __static_init_MMXAvailable_245() });
    &mut (*(cell as *const MMXAvailable_245_SyncCell<bool> as *mut MMXAvailable_245_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_246_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_246_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_246_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_246_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_246() -> RunningAsDLL_246_SyncCell<bool> {
    RunningAsDLL_246_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_246: std::sync::OnceLock<RunningAsDLL_246_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_246_get() -> &'static bool {
    &RunningAsDLL_246.get_or_init(|| unsafe { __static_init_RunningAsDLL_246() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_246_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_246.get_or_init(|| unsafe { __static_init_RunningAsDLL_246() });
    &mut (*(cell as *const RunningAsDLL_246_SyncCell<bool> as *mut RunningAsDLL_246_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningFromEditor_247_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningFromEditor_247_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningFromEditor_247_SyncCell<T> {}
unsafe impl<T> Send for RunningFromEditor_247_SyncCell<T> {}

unsafe fn __static_init_RunningFromEditor_247() -> RunningFromEditor_247_SyncCell<bool> {
    RunningFromEditor_247_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RunningFromEditor_247: std::sync::OnceLock<RunningFromEditor_247_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningFromEditor_247_get() -> &'static bool {
    &RunningFromEditor_247.get_or_init(|| unsafe { __static_init_RunningFromEditor_247() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningFromEditor_247_get_mut() -> &'static mut bool {
    let cell = RunningFromEditor_247.get_or_init(|| unsafe { __static_init_RunningFromEditor_247() });
    &mut (*(cell as *const RunningFromEditor_247_SyncCell<bool> as *mut RunningFromEditor_247_SyncCell<bool>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_0_get();
    *_1_2_23_get();
    *_1_3_24_get();
    *_1_4_25_get();
    *_3_4_26_get();
    *_2_3_27_get();
    *IsVQ640_38_get();
    *GameVersion_39_get();
    *Debug_MotionCapture_40_get();
    *Debug_Rotate_41_get();
    *Debug_Quiet_42_get();
    *Debug_Cheat_43_get();
    *Debug_Remap_44_get();
    *Debug_Icon_45_get();
    *Debug_Flag_46_get();
    *Debug_Lose_47_get();
    *Debug_Win_48_get();
    *Debug_Map_49_get();
    *Debug_Passable_50_get();
    *Debug_Unshroud_51_get();
    *Debug_Threat_52_get();
    *Debug_Find_Path_53_get();
    *Debug_Check_Map_54_get();
    *Debug_Playtest_55_get();
    *Debug_Heap_Dump_56_get();
    *Debug_Smart_Print_57_get();
    *Debug_Trap_Check_Heap_58_get();
    *Debug_Modem_Dump_59_get();
    *Debug_Print_Events_60_get();
    *Debug_Force_Crash_61_get();
    *Aircraft_62_get();
    *Anims_63_get();
    *Buildings_64_get();
    *Bullets_65_get();
    *Factories_66_get();
    *Houses_67_get();
    *Infantry_68_get();
    *Overlays_69_get();
    *Smudges_70_get();
    *Teams_71_get();
    *TeamTypes_72_get();
    *Templates_73_get();
    *Terrains_74_get();
    *Triggers_75_get();
    *Units_76_get();
    *Vessels_77_get();
    *TriggerTypes_78_get();
    *HouseTypes_79_get();
    *BuildingTypes_80_get();
    *AircraftTypes_81_get();
    *InfantryTypes_82_get();
    *BulletTypes_83_get();
    *AnimTypes_84_get();
    *UnitTypes_85_get();
    *VesselTypes_86_get();
    *TemplateTypes_87_get();
    *TerrainTypes_88_get();
    *OverlayTypes_89_get();
    *SmudgeTypes_90_get();
    *TeamFormData_91_get();
    *FormMove_92_get();
    *FormSpeed_93_get();
    *FormMaxSpeed_94_get();
    *_staging_buffer_95_get();
    *IsTanyaDead_96_get();
    *SaveTanya_97_get();
    *AntsEnabled_98_get();
    *NewUnitsEnabled_99_get();
    *SecretUnitsEnabled_100_get();
    *MTankDistance_101_get();
    *OverrideNewUnitsEnabled_102_get();
    *CarrierLaunchDelay_103_get();
    *NewINIFormat_104_get();
    *TimeQuake_105_get();
    *PendingTimeQuake_106_get();
    *TimeQuakeCenter_107_get();
    *QuakeUnitDamage_108_get();
    *QuakeBuildingDamage_109_get();
    *QuakeInfantryDamage_110_get();
    *QuakeDelay_111_get();
    *ChronoTankDuration_112_get();
    *EngineerDamage_113_get();
    *EngineerCaptureLevel_114_get();
    *Hard_Error_Occured_115_get();
    *WWMouse_116_get();
    *SysMemPage_117_get();
    *WindowsTimer_118_get();
    *ScreenWidth_119_get();
    *ScreenHeight_120_get();
    *ModeXBuff_121_get();
    *InMovie_122_get();
    *hInstance_123_get();
    *AllDone_124_get();
    *GameInFocus_125_get();
    *FastKey_126_get();
    *NameOverride_127_get();
    *NameIDOverride_128_get();
    *MissionControl_129_get();
    *TutorialText_130_get();
    *RuleINI_131_get();
    *AftermathINI_132_get();
    *Rule_133_get();
    *Keyboard_134_get();
    *ColorRemaps_135_get();
    *MetalScheme_136_get();
    *GreyScheme_137_get();
    *NonCriticalRandomNumber_138_get();
    *CryptRandom_139_get();
    *CurrentObject_140_get();
    *PreserveVQAScreen_141_get();
    *BreakoutAllowed_142_get();
    *Brokeout_143_get();
    *SlowPalette_144_get();
    *Scen_145_get();
    *SpeakQueue_146_get();
    *ScoresPresent_147_get();
    *AllowVoice_148_get();
    *Frame_149_get();
    *PlayerWins_150_get();
    *PlayerLoses_151_get();
    *PlayerRestarts_152_get();
    *PlayerAborts_153_get();
    *SpeechBuffer_154_get();
    *SpeechRecord_155_get();
    *TheaterBuffer_156_get();
    *SpareTicks_157_get();
    *PathCount_158_get();
    *CellCount_159_get();
    *TargetScan_160_get();
    *SidebarRedraws_161_get();
    *MonoArray_162_get();
    *MonoPage_163_get();
    *TheaterData_164_get();
    *MoviesMix_165_get();
    *GeneralMix_166_get();
    *ScoreMix_167_get();
    *MainMix_168_get();
    *ConquerMix_169_get();
    *Options_170_get();
    *Logic_171_get();
    *Theme_172_get();
    *Map_173_get();
    *Score_174_get();
    *CreditDisplay_175_get();
    *Special_176_get();
    *PassedProximity_177_get();
    *Whom_178_get();
    *ScenarioInit_179_get();
    *SpecialFlag_180_get();
    *BuildLevel_181_get();
    *SystemStrings_182_get();
    *DebugStrings_183_get();
    *GameActive_184_get();
    *LParam_185_get();
    *Metal12FontPtr_186_get();
    *MapFontPtr_187_get();
    *TypeFontPtr_188_get();
    *Font3Ptr_189_get();
    *Font6Ptr_190_get();
    *EditorFont_191_get();
    *Font8Ptr_192_get();
    *FontLEDPtr_193_get();
    *VCRFontPtr_194_get();
    *ScoreFontPtr_195_get();
    *GradFont6Ptr_196_get();
    *PlayerPtr_197_get();
    *CCPalette_198_get();
    *GamePalette_199_get();
    *BlackPalette_200_get();
    *WhitePalette_201_get();
    *OriginalPalette_202_get();
    *ScorePalette_203_get();
    *OutList_204_get();
    *DoList_205_get();
    *HouseTriggers_206_get();
    *MapTriggers_207_get();
    *MapTriggerID_208_get();
    *LogicTriggers_209_get();
    *LogicTriggerID_210_get();
    *Base_211_get();
    *Carryover_212_get();
    *ScenarioCRC_213_get();
    *Session_214_get();
    *NewMaxAheadFrame1_215_get();
    *NewMaxAheadFrame2_216_get();
    *bAftermathMultiplayer_217_get();
    *Ipx_218_get();
    *Seed_219_get();
    *CustomSeed_220_get();
    *WindowList_221_get();
    *MenuList_222_get();
    *VisiblePage_223_get();
    *HiddenPage_224_get();
    *SeenBuff_225_get();
    *HidPage_226_get();
    *SoundOn_227_get();
    *FrameTimer_228_get();
    *CountDownTimer_229_get();
    *NewConfig_230_get();
    *LastTheater_231_get();
    *SpecialDialog_232_get();
    *RequiredCD_233_get();
    *CurrentCD_234_get();
    *MouseInstalled_235_get();
    *LogLevel_236_get();
    *LogLevelTime_237_get();
    *LogLastTime_238_get();
    *LogDump_Print_239_get();
    *TickCount_240_get();
    *InDebugger_241_get();
    *ReadyToQuit_242_get();
    *UnitBuildPenalty_243_get();
    *bAutoSonarPulse_244_get();
    *MMXAvailable_245_get();
    *RunningAsDLL_246_get();
    *RunningFromEditor_247_get();
}
