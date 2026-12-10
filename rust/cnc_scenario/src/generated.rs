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
    pub Data: anon_28,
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
pub type GameType = c_char;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_LAN: GameType = 1;
pub const GameType_GAME_INTERNET: GameType = 2;
pub const GameType_GAME_MODEM: GameType = 3;
pub const GameType_GAME_SKIRMISH: GameType = 4;
pub const GameType_GAME_COUNT: GameType = 5;
pub const GameType_GAME_FIRST: GameType = 0;
pub type DirType = c_char;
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
pub unsafe fn Cell_Coord_39(mut c: i16) -> u64 {
    return (c as u64);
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
pub type PlayerColorType = c_char;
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
pub type ScenarioPlayerEnum = c_char;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NONE: ScenarioPlayerEnum = -1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_SPAIN: ScenarioPlayerEnum = 0;
pub const ScenarioPlayerEnum_SCEN_PLAYER_GREECE: ScenarioPlayerEnum = 1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_USSR: ScenarioPlayerEnum = 2;
pub const ScenarioPlayerEnum_SCEN_PLAYER_JP: ScenarioPlayerEnum = 3;
pub const ScenarioPlayerEnum_SCEN_PLAYER_2PLAYER: ScenarioPlayerEnum = 4;
pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 5;
pub const ScenarioPlayerEnum_SCEN_PLAYER_COUNT: ScenarioPlayerEnum = 6;
pub const ScenarioPlayerEnum_SCEN_PLAYER_FIRST: ScenarioPlayerEnum = 0;
pub type ScenarioDirEnum = c_char;
pub const ScenarioDirEnum_SCEN_DIR_NONE: ScenarioDirEnum = -1;
pub const ScenarioDirEnum_SCEN_DIR_EAST: ScenarioDirEnum = 0;
pub const ScenarioDirEnum_SCEN_DIR_WEST: ScenarioDirEnum = 1;
pub const ScenarioDirEnum_SCEN_DIR_COUNT: ScenarioDirEnum = 2;
pub const ScenarioDirEnum_SCEN_DIR_FIRST: ScenarioDirEnum = 0;
pub type ScenarioVarEnum = c_char;
pub const ScenarioVarEnum_SCEN_VAR_NONE: ScenarioVarEnum = -1;
pub const ScenarioVarEnum_SCEN_VAR_A: ScenarioVarEnum = 0;
pub const ScenarioVarEnum_SCEN_VAR_B: ScenarioVarEnum = 1;
pub const ScenarioVarEnum_SCEN_VAR_C: ScenarioVarEnum = 2;
pub const ScenarioVarEnum_SCEN_VAR_D: ScenarioVarEnum = 3;
pub const ScenarioVarEnum_SCEN_VAR_COUNT: ScenarioVarEnum = 4;
pub const ScenarioVarEnum_SCEN_VAR_LOSE: ScenarioVarEnum = 5;
pub const ScenarioVarEnum_SCEN_VAR_FIRST: ScenarioVarEnum = 0;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type FacingType = c_char;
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
pub type InfantryType = c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_E6: InfantryType = 5;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 6;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_PILLBOX: StructType = 0;
pub const StructType_STRUCT_COUNT: StructType = 1;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type LandType = c_char;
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
pub type TActionType = c_char;
pub const TActionType_TACTION_NONE: TActionType = -1;
pub const TActionType_TACTION_ALLOWWIN: TActionType = 0;
pub const TActionType_TACTION_LOSE: TActionType = 1;
pub const TActionType_TACTION_SET_GLOBAL: TActionType = 2;
pub const TActionType_TACTION_TEXT_TRIGGER: TActionType = 3;
pub const TActionType_TACTION_COUNT: TActionType = 4;
pub const TActionType_TACTION_FIRST: TActionType = 0;
pub type TMissionType = c_char;
pub const TMissionType_TMISSION_NONE: TMissionType = -1;
pub const TMissionType_TMISSION_SET_GLOBAL: TMissionType = 0;
pub const TMissionType_TMISSION_COUNT: TMissionType = 1;
pub const TMissionType_TMISSION_FIRST: TMissionType = 0;
pub type VoxType = c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_ACCOMPLISHED: VoxType = 0;
pub const VoxType_VOX_FAIL: VoxType = 1;
pub const VoxType_VOX_COUNT: VoxType = 2;
pub const VoxType_VOX_FIRST: VoxType = 0;
pub type MouseType = c_char;
pub const MouseType_MOUSE_NONE: MouseType = -1;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub const MouseType_MOUSE_COUNT: MouseType = 1;
pub const MouseType_MOUSE_FIRST: MouseType = 0;
pub type AttachType = c_char;
pub const AttachType_ATTACH_NONE: AttachType = -1;
pub const AttachType_ATTACH_GENERAL: AttachType = 0;
pub const AttachType_ATTACH_HOUSE: AttachType = 1;
pub const AttachType_ATTACH_MAP: AttachType = 2;
pub const AttachType_ATTACH_COUNT: AttachType = 3;
pub const AttachType_ATTACH_FIRST: AttachType = 0;
pub type MPGameModeType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct INIClass {}
impl INIClass {
pub unsafe fn Load_1(this: *mut Self, mut _a0: *mut c_void) -> bool {
        return false;
    }
pub unsafe fn Load_2(this: *mut Self, mut _a0: *mut c_void, mut _a1: bool) -> bool {
        return false;
    }
pub unsafe fn Save(this: *mut Self, mut _a0: *mut c_void) -> i32 {
        return 0;
    }
pub unsafe fn Clear(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
    ) -> bool {
        return true;
    }
pub unsafe fn Is_Present(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
    ) -> bool {
        return false;
    }
pub unsafe fn Get_Int(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut d: i32,
    ) -> i32 {
        return d;
    }
pub unsafe fn Get_Bool(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut d: bool,
    ) -> bool {
        return d;
    }
pub unsafe fn Get_Fixed(
        this: *mut Self,
        __return: *mut fixed,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        d: *mut fixed,
    ) {
        std::ptr::copy(d, __return, 1);;
        return;
    }
pub unsafe fn Get_String(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut d: *const c_char,
        mut b: *mut c_char,
        mut n: i32,
    ) -> i32 {
        if (!(b).is_null()) && ((n) > (0)) {
            (unsafe {
                cnc_strncpy(
                    b,
                    if !(d).is_null() { d } else { c"".as_ptr() },
                    (((n) - (1)) as usize),
                )
            });
            (*b.offset(((n) - (1)) as isize)) = (0 as c_char);
        }
        return 0;
    }
pub unsafe fn Get_TextBlock(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *mut c_char,
        mut _a2: i32,
    ) -> i32 {
        return 0;
    }
pub unsafe fn Put_Int(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut _a2: i32,
        mut _a3: i32,
    ) -> bool {
        return true;
    }
pub unsafe fn Put_Bool(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut _a2: bool,
    ) -> bool {
        return true;
    }
pub unsafe fn Put_Fixed(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        _a2: *mut fixed,
    ) -> bool {
        return true;
    }
pub unsafe fn Put_String(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut _a2: *const c_char,
    ) -> bool {
        return true;
    }
pub unsafe fn Put_TextBlock(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
    ) -> bool {
        return true;
    }
pub unsafe fn Load_3(this: *mut Self, _a0: *const CCFileClass) -> bool {
        return false;
    }
pub unsafe fn Load_4(this: *mut Self, _a0: *const CCFileClass, mut _a1: bool) -> bool {
        return false;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCINIClass {}
impl CCINIClass {
pub unsafe fn Load_1(this: *mut Self, mut _a0: *const c_char) -> bool {
        return false;
    }
pub unsafe fn Get_HousesType(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut d: HousesType,
    ) -> HousesType {
        return d;
    }
pub unsafe fn Get_VQType(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut d: VQType,
    ) -> VQType {
        return d;
    }
pub unsafe fn Get_ThemeType(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut d: ThemeType,
    ) -> ThemeType {
        return d;
    }
pub unsafe fn Put_HousesType(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut _a2: HousesType,
    ) -> bool {
        return true;
    }
pub unsafe fn Put_VQType(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut _a2: VQType,
    ) -> bool {
        return true;
    }
pub unsafe fn Put_ThemeType(
        this: *mut Self,
        mut _a0: *const c_char,
        mut _a1: *const c_char,
        mut _a2: ThemeType,
    ) -> bool {
        return true;
    }
pub unsafe fn Load_2(this: *mut Self, _a0: *const CCFileClass) -> bool {
        return false;
    }
pub unsafe fn Load_3(this: *mut Self, _a0: *const CCFileClass, mut _a1: bool) -> bool {
        return false;
    }
}
#[repr(C)]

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
pub struct GraphicBufferClass {}
impl GraphicBufferClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: *mut c_void,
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
        mut _a0: *const c_char,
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
#[derive(Copy, Clone, Default)]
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
pub unsafe fn Prog_End_51(mut _a0: *const c_char, mut _a1: bool) {}
pub unsafe fn Force_CD_Available_52(mut _a0: i32) -> bool {
    return true;
}
pub unsafe fn Emergency_Exit_53(mut _a0: i32) -> bool {
    return false;
}
pub unsafe fn String_Pixel_Width_61(mut _a0: *const c_char) -> i32 {
    return 0;
}
pub unsafe fn Char_Pixel_Width_62(mut _a0: c_char) -> i32 {
    return 0;
}
pub unsafe fn GlyphX_Debug_Print_63(mut _a0: *const c_char) {}
pub unsafe fn GlyphX_Debug_Print_64(_a0: *mut CCFileClass) {}
pub unsafe fn Format_Window_String_65(
    mut _a0: *mut c_char,
    mut _a1: i32,
    mut _a2: i32,
    mut _a3: i32,
) {
}
pub unsafe fn Format_Window_String_66(mut _a0: *mut c_char) {}
pub unsafe fn Set_Font_Palette_67() {}
pub unsafe fn Set_Font_Palette_68(_a0: *mut PaletteClass) {}
pub unsafe fn Set_Font_Palette_69(mut _a0: i32) {}
pub unsafe fn Set_Font_Palette_70(mut _a0: *mut u8) {}
pub unsafe fn Map_Selection_71() -> *const c_char {
    return c"".as_ptr();
}
pub unsafe fn Load_Title_Screen_72() {}
pub unsafe fn Load_Title_Screen_73(
    mut _a0: *const c_char,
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
#[derive(Copy, Clone)]
pub struct SurfacesRec {
    pub SurfacesRestored: bool,
}
impl Default for SurfacesRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SurfacesRec = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ScoreRec {}
impl ScoreRec {
    pub unsafe fn Init(this: *mut Self) {}
    pub unsafe fn Presentation(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BaseRec {}
impl BaseRec {
    pub unsafe fn Init(this: *mut Self) {}
    pub unsafe fn Read_INI(this: *mut Self, _a0: *mut CCINIClass) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LogicRec {}
impl LogicRec {
    pub unsafe fn Init(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CurrentObjectRec {}
impl CurrentObjectRec {
    pub unsafe fn Clear_All(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialRec {
    pub IsTGrowth: bool,
    pub IsTSpread: bool,
    pub IsCaptureTheFlag: bool,
}
impl Default for SpecialRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialRec = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn _stricmp_86(mut a: *const c_char, mut b: *const c_char) -> i32 {
    return cnc_strcasecmp(
        if !(a).is_null() { a } else { c"".as_ptr() },
        if !(b).is_null() { b } else { c"".as_ptr() },
    );
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub CNC_UnlimboCalls: i32,
    pub CNC_LastUnlimboCoord: u64,
    pub IsInLimbo: bool,
    pub Strength: i32,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Unlimbo(this: *mut Self, mut c: u64, mut _a1: DirType) -> bool {
        (*this).CNC_UnlimboCalls.postfix_inc();
        (*this).CNC_LastUnlimboCoord = c;
        return false;
    }
    pub unsafe fn Init() {}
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
#[derive(Copy, Clone, Default)]
pub struct TechnoClass {}
impl TechnoClass {
    pub unsafe fn Set_Mission_1(this: *mut Self, mut _a0: MissionType) {}
    pub unsafe fn Set_Mission_2(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClassRef {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass_ControlRec {
    pub TechLevel: i32,
    pub InitialCredits: i32,
}
impl Default for HouseClass_ControlRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass_ControlRec = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]

pub struct HouseClass {
    pub ActLike: HousesType,
    pub Credits: i32,
    pub Class: *mut HouseTypeClassRef,
    pub CostBias: fixed,
    pub IniName: [c_char; 32],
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
    pub Center: u64,
}
impl HouseClass {
    pub unsafe fn Assign_Handicap(this: *mut Self, mut d: DiffType) {
        (*this).LastHandicap = (d as i32);
    }
    pub unsafe fn Available_Money(this: *mut Self) -> i32 {
        return (*this).Credits;
    }
    pub unsafe fn As_Pointer(mut _a0: HousesType) -> *mut HouseClass {
        return (&raw mut (*h_87_get_mut())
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct h_87_SyncCell<T>(T);
impl<T> std::ops::Deref for h_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for h_87_SyncCell<T> {}
unsafe impl<T> Send for h_87_SyncCell<T> {}

unsafe fn __static_init_h_87() -> h_87_SyncCell<HouseClass> {
    h_87_SyncCell(unsafe { 
    {
        let mut __v: HouseClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static h_87: std::sync::OnceLock<h_87_SyncCell<HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn h_87_get() -> &'static HouseClass {
    &h_87.get_or_init(|| unsafe { __static_init_h_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn h_87_get_mut() -> &'static mut HouseClass {
    let cell = h_87.get_or_init(|| unsafe { __static_init_h_87() });
    &mut (*(cell as *const h_87_SyncCell<HouseClass> as *mut h_87_SyncCell<HouseClass>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapStub_BuildingClass_ptr_ {
    pub items: [*mut BuildingClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl Default for HeapStub_BuildingClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_BuildingClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapStub_UnitClass_ptr_ {
    pub items: [*mut UnitClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl Default for HeapStub_UnitClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_UnitClass_ptr_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapStub_InfantryClass_ptr_ {
    pub items: [*mut InfantryClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl Default for HeapStub_InfantryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_InfantryClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapStub_VesselClass_ptr_ {
    pub items: [*mut VesselClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl Default for HeapStub_VesselClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_VesselClass_ptr_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapStub_AircraftClass_ptr_ {
    pub items: [*mut AircraftClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl Default for HeapStub_AircraftClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_AircraftClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapStub_HouseClass_ptr_ {
    pub items: [*mut HouseClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl Default for HeapStub_HouseClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_HouseClass_ptr_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapStub_TriggerTypeClass_ptr_ {
    pub items: [*mut TriggerTypeClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl Default for HeapStub_TriggerTypeClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_TriggerTypeClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapStub_InfantryTypeClass_ptr_ {
    pub items: [*mut InfantryTypeClass; 2048],
    pub count: i32,
    pub length: i32,
}
impl Default for HeapStub_InfantryTypeClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_InfantryTypeClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HeapStub_SessionPlayerPtr_ptr_ {
    pub items: [*mut SessionPlayerPtr; 2048],
    pub count: i32,
    pub length: i32,
}
impl Default for HeapStub_SessionPlayerPtr_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub_SessionPlayerPtr_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub House: HousesType,
    pub Cost: i32,
    pub Type: StructType,
    pub IsCaptureable: bool,
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut _a0: StructType) -> *mut BuildingTypeClass {
        return &mut (*b_89_get_mut());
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct b_89_SyncCell<T>(T);
impl<T> std::ops::Deref for b_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for b_89_SyncCell<T> {}
unsafe impl<T> Send for b_89_SyncCell<T> {}

unsafe fn __static_init_b_89() -> b_89_SyncCell<BuildingTypeClass> {
    b_89_SyncCell(unsafe { 
    {
        let mut __v: BuildingTypeClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static b_89: std::sync::OnceLock<b_89_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn b_89_get() -> &'static BuildingTypeClass {
    &b_89.get_or_init(|| unsafe { __static_init_b_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn b_89_get_mut() -> &'static mut BuildingTypeClass {
    let cell = b_89.get_or_init(|| unsafe { __static_init_b_89() });
    &mut (*(cell as *const b_89_SyncCell<BuildingTypeClass> as *mut b_89_SyncCell<BuildingTypeClass>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass_ControlRec {
    pub TechLevel: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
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
    pub unsafe fn Unlimbo(this: *mut Self, mut _a0: u64, mut _a1: DirType) -> bool {
        return false;
    }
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
pub struct UnitClass {
    pub IsInLimbo: bool,
    pub Strength: i32,
}
impl UnitClass {
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
    pub unsafe fn construct_1(this: *mut Self, mut _a0: UnitType, mut _a1: *mut HouseClass) {}
    pub unsafe fn construct_2(this: *mut Self, mut _a0: UnitType, mut _a1: *mut HouseTypeClass) {}
    pub unsafe fn construct_3(this: *mut Self, mut _a0: UnitType, mut _a1: i32) {}
    pub unsafe fn construct_4(this: *mut Self, mut _a0: UnitType, mut _a1: HousesType) {}
    pub unsafe fn Init() {}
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
pub struct InfantryClass {
    pub IsInLimbo: bool,
    pub Strength: i32,
    pub Type: InfantryType,
}
impl InfantryClass {
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
    pub unsafe fn construct_1(this: *mut Self, mut _a0: InfantryType, mut _a1: *mut HouseClass) {
        (&raw mut (*this).Type).write((0 as c_char));
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut _a0: InfantryType,
        mut _a1: *mut HouseTypeClass,
    ) {
        (&raw mut (*this).Type).write((0 as c_char));
    }
    pub unsafe fn construct_3(this: *mut Self, mut _a0: InfantryType, mut _a1: HousesType) {
        (&raw mut (*this).Type).write((0 as c_char));
    }
    pub unsafe fn Init() {}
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
#[derive(Copy, Clone, Default)]
pub struct VesselClass {
    pub IsInLimbo: bool,
    pub Strength: i32,
}
impl VesselClass {
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {}
impl AircraftClass {
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimClass {}
impl AnimClass {
    pub unsafe fn Init() {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletClass {}
impl BulletClass {
    pub unsafe fn Init() {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayClass {}
impl OverlayClass {
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeClass {}
impl SmudgeClass {
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainClass {}
impl TerrainClass {
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateClass {}
impl TemplateClass {
    pub unsafe fn Init() {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamClass {}
impl TeamClass {
    pub unsafe fn Init() {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FactoryClass {}
impl FactoryClass {
    pub unsafe fn Init() {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {}
impl GadgetClass {
    pub unsafe fn Set_Color_Scheme(mut _a0: *mut RemapControlType) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SystemTimerClass {}
impl SystemTimerClass {
    pub unsafe fn Get(this: *mut Self) -> i32 {
        return 0;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    pub IsCivilian: bool,
    pub GraphicName: [c_char; 8],
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut _a0: InfantryType) -> *mut InfantryTypeClass {
        return &mut (*x_90_get_mut());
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct x_90_SyncCell<T>(T);
impl<T> std::ops::Deref for x_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for x_90_SyncCell<T> {}
unsafe impl<T> Send for x_90_SyncCell<T> {}

unsafe fn __static_init_x_90() -> x_90_SyncCell<InfantryTypeClass> {
    x_90_SyncCell(unsafe { 
    {
        let mut __v: InfantryTypeClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static x_90: std::sync::OnceLock<x_90_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn x_90_get() -> &'static InfantryTypeClass {
    &x_90.get_or_init(|| unsafe { __static_init_x_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn x_90_get_mut() -> &'static mut InfantryTypeClass {
    let cell = x_90.get_or_init(|| unsafe { __static_init_x_90() });
    &mut (*(cell as *const x_90_SyncCell<InfantryTypeClass> as *mut x_90_SyncCell<InfantryTypeClass>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventData {
    pub Value: i32,
    pub House: HousesType,
}
impl Default for EventData {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventData = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamMissionRec {
    pub Mission: TMissionType,
    pub Data: EventData,
}
impl Default for TeamMissionRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMissionRec = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub NamePtr: *mut c_char,
    pub MissionList: [TeamMissionRec; 16],
    pub MissionCount: i32,
}
impl TeamTypeClass {
    pub unsafe fn From_Name(mut _a0: *const c_char) -> *mut TeamTypeClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn Init() {}
    pub unsafe fn Read_INI(_a0: *mut CCINIClass) {}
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
pub struct WeaponTypeClass {
    pub Burst: i32,
}
impl WeaponTypeClass {
    pub unsafe fn From_Name(mut _a0: *const c_char) -> *mut WeaponTypeClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Pointer_3(mut _a0: *mut WeaponTypeClass) -> *mut WeaponTypeClass {
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Pointer_4(mut _a0: i32) -> *mut WeaponTypeClass {
        return std::ptr::null_mut();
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
#[derive(Copy, Clone, Default)]
pub struct TriggerListStub {}
impl TriggerListStub {
    pub unsafe fn Add(this: *mut Self, mut _a0: *mut TriggerClass) {}
    pub unsafe fn Clear(this: *mut Self) {}
}
pub unsafe fn Find_Or_Make_102(mut _a0: *mut TriggerTypeClass) -> *mut TriggerClass {
    return std::ptr::null_mut();
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
    pub unsafe fn operator_new(mut n: usize) -> *mut c_void {
        return cnc_malloc(n);
    }
    pub unsafe fn Create(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PlayerRec {
    pub Color: i32,
    pub Name: [c_char; 12],
    pub House: HousesType,
    pub ID: i32,
}
impl Default for PlayerRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerRec = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionPlayerPtr {
    pub Player: PlayerRec,
    pub Name: [c_char; 12],
}
impl Default for SessionPlayerPtr {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionPlayerPtr = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionOptionsRec {
    pub AIPlayers: i32,
    pub UnitCount: i32,
    pub Goodies: bool,
    pub Credits: i32,
    pub BuiltBase: i32,
    pub Bases: i32,
}
impl Default for SessionOptionsRec {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionOptionsRec = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MessagesRec {}
impl MessagesRec {
    pub unsafe fn Reset(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass2 {
    pub Type: GameType,
    pub Play: bool,
    pub GamesPlayed: i32,
    pub CurGame: i32,
    pub GameName: [c_char; 12],
    pub ScenarioIsOfficial: bool,
    pub MaxPlayers: i32,
    pub NumPlayers: i32,
    pub Players: HeapStub_SessionPlayerPtr_ptr_,
    pub Options: SessionOptionsRec,
    pub Messages: MessagesRec,
}
impl Default for SessionClass2 {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass2 = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TextButtonClass {
    pub X: i32,
    pub Width: i32,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: *const c_char,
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
        mut _a1: *const c_char,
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
        mut _a1: *const c_char,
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
        mut _a1: *const c_char,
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
impl Default for TextButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TextButtonClass = std::mem::zeroed();
                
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
    mut _a0: *const c_char,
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
#[derive(Copy, Clone)]
pub struct FrameTimerClass {
    pub Value: i32,
}
impl FrameTimerClass {
    pub unsafe fn construct_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).Value).write(v);
    }
}
impl Default for FrameTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FrameTimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TTimerClass_FrameTimerClass_ {
    pub Value: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub Value: i32,
    pub Duration: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RandomClass {
    pub Seed: u64,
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
#[derive(Copy, Clone, Default)]
pub struct PaletteClass {}
impl PaletteClass {
    pub unsafe fn Set_1(this: *mut Self) {}
    pub unsafe fn Set_2(this: *mut Self, mut _a0: i32, mut _a1: Option<unsafe fn()>) {}
    pub unsafe fn Get_Data(this: *mut Self) -> *mut u8 {
        return std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub R: u8,
    pub G: u8,
    pub B: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OptionsClass {}
impl OptionsClass {
    pub unsafe fn Get_Saturation(this: *mut Self, __return: *mut fixed) {
        __return.write({
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_5(&raw mut __v, 1, 1);
            __v
        });
        return;
    }
    pub unsafe fn Get_Brightness(this: *mut Self, __return: *mut fixed) {
        __return.write({
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_5(&raw mut __v, 1, 1);
            __v
        });
        return;
    }
    pub unsafe fn Get_Tint(this: *mut Self, __return: *mut fixed) {
        __return.write({
            let mut __v: fixed = std::mem::zeroed();
            fixed::construct_5(&raw mut __v, 0, 1);
            __v
        });
        return;
    }
    pub unsafe fn Get_Contrast(this: *mut Self, __return: *mut fixed) {
        __return.write({
            let mut __v: fixed = std::mem::zeroed();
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
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
impl ThemeClass {
    pub unsafe fn Stop(this: *mut Self) {}
    pub unsafe fn Queue_Song(this: *mut Self, mut _a0: ThemeType) {}
    pub unsafe fn Is_Playing(this: *mut Self) -> bool {
        return false;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass {}
impl SidebarClass {
    pub unsafe fn Refresh(this: *mut Self) {}
    pub unsafe fn Add_Building(this: *mut Self) {}
    pub unsafe fn Activate(this: *mut Self, mut _a0: i32) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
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
    pub unsafe fn Read_Binary_12(this: *mut Self, mut _a0: *mut c_void, mut _a1: *mut i32) {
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
        return 0_i16;
    }
    pub unsafe fn Nearby_Location_16(this: *mut Self, mut _a0: i16, mut _a1: SpeedType) -> i16 {
        return 0_i16;
    }
    pub unsafe fn Init_Clear(this: *mut Self) {}
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut _a0: u64) {}
    pub unsafe fn All_To_Look(this: *mut Self, mut _a0: *mut HouseClass, mut _a1: bool) {}
    pub unsafe fn operator_index(this: *mut Self, mut c: i16) -> *mut CellClass {
        return &mut (*this).cells[(c as u16) as usize];
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]

pub struct HouseTypeClass {
    pub Prefix: c_char,
    pub ArmorBias: fixed,
    pub ROFBias: fixed,
}
impl HouseTypeClass {
    pub unsafe fn construct(this: *mut Self, mut p: c_char) {
        (&raw mut (*this).Prefix).write(p);
        fixed::construct_1(&raw mut (*this).ArmorBias, 1);
        fixed::construct_1(&raw mut (*this).ROFBias, 1);
    }
    pub unsafe fn As_Reference(mut h: HousesType) -> *mut HouseTypeClass {
        if !((*tbl_108_get_mut())[(0) as usize].Prefix != 0) {
            (*tbl_108_get_mut())
                [((HousesType_HOUSE_SPAIN as i32) + (1)) as usize]
                .Prefix = ('S' as c_char);
            (*tbl_108_get_mut())
                [((HousesType_HOUSE_GREECE as i32) + (1)) as usize]
                .Prefix = ('G' as c_char);
            (*tbl_108_get_mut())
                [((HousesType_HOUSE_USSR as i32) + (1)) as usize]
                .Prefix = ('U' as c_char);
            (*tbl_108_get_mut())
                [((HousesType_HOUSE_JP as i32) + (1)) as usize]
                .Prefix = ('J' as c_char);
            (*tbl_108_get_mut())
                [((HousesType_HOUSE_MULTI1 as i32) + (1)) as usize]
                .Prefix = ('M' as c_char);
        }
        return &mut (*tbl_108_get_mut())
            [((h as i32) + (1)) as usize];
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();
                HouseTypeClass::construct(&raw mut __v, (0 as c_char));
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct tbl_108_SyncCell<T>(T);
impl<T> std::ops::Deref for tbl_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for tbl_108_SyncCell<T> {}
unsafe impl<T> Send for tbl_108_SyncCell<T> {}

unsafe fn __static_init_tbl_108() -> tbl_108_SyncCell<[HouseTypeClass; 32]> {
    tbl_108_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            HouseTypeClass::construct(&raw mut __v, (0 as c_char));
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static tbl_108: std::sync::OnceLock<tbl_108_SyncCell<[HouseTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn tbl_108_get() -> &'static [HouseTypeClass; 32] {
    &tbl_108.get_or_init(|| unsafe { __static_init_tbl_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn tbl_108_get_mut() -> &'static mut [HouseTypeClass; 32] {
    let cell = tbl_108.get_or_init(|| unsafe { __static_init_tbl_108() });
    &mut (*(cell as *const tbl_108_SyncCell<[HouseTypeClass; 32]> as *mut tbl_108_SyncCell<[HouseTypeClass; 32]>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: *const c_char) {}
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return false;
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

pub type TEventType = c_char;
pub const TEventType_TEVENT_NONE: TEventType = -1;
pub const TEventType_TEVENT_GLOBAL_SET: TEventType = 0;
pub const TEventType_TEVENT_GLOBAL_CLEAR: TEventType = 1;
pub const TEventType_TEVENT_ALL_DESTROYED: TEventType = 2;
pub const TEventType_TEVENT_DESTROYED: TEventType = 3;
pub const TEventType_TEVENT_COUNT: TEventType = 4;
pub const TEventType_TEVENT_FIRST: TEventType = 0;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerEventClass {
    pub Event: TEventType,
    pub Data: EventData,
}
impl TriggerEventClass {
    pub unsafe fn Reset_2(this: *mut Self, _a0: *mut TriggerEventClass) {}
    pub unsafe fn Reset_3(this: *mut Self) {}
}
impl Default for TriggerEventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerEventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
pub struct TriggerActionClass {
    pub Action: TActionType,
    pub Data: EventData,
    pub Trigger: TriggerActionClass_TriggerRec,
}
impl Default for TriggerActionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerActionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_110 = u32;
pub const anon_110_VOLATILE: anon_110 = 0;
#[repr(C)]
#[derive(Copy, Clone)]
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
    pub unsafe fn From_Name(mut _a0: *const c_char) -> *mut TriggerTypeClass {
        return std::ptr::null_mut();
    }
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
pub struct TriggerClass {
    pub Class: *mut TriggerTypeClass,
    pub Event1: TriggerEventClass,
    pub Event2: TriggerEventClass,
}
impl TriggerClass {
    pub unsafe fn Init() {}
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
impl Default for TriggerHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerHeap = std::mem::zeroed();
                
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
pub unsafe fn Weapon_From_Name_136(mut _a0: *const c_char) -> *mut WeaponTypeClass {
    return std::ptr::null_mut();
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut _a0: *const c_char) -> *const c_void {
        return std::ptr::null();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
pub unsafe fn Play_Sample_138(mut _a0: *const c_void, mut _a1: i32, mut _a2: i32) {}
#[repr(C)]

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
    pub ScenarioName: [c_char; 512],
    pub Description: [c_char; 44],
    pub IntroMovie: VQType,
    pub BriefMovie: VQType,
    pub WinMovie: VQType,
    pub WinMovie2: VQType,
    pub WinMovie3: VQType,
    pub WinMovie4: VQType,
    pub LoseMovie: VQType,
    pub ActionMovie: VQType,
    pub BriefingText: [c_char; 1024],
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
                Theater: (0 as c_char),
                ScenarioName: [(0 as c_char); 512],
                Description: [(0 as c_char); 44],
                IntroMovie: 0_i32,
                BriefMovie: 0_i32,
                WinMovie: 0_i32,
                WinMovie2: 0_i32,
                WinMovie3: 0_i32,
                WinMovie4: 0_i32,
                LoseMovie: 0_i32,
                ActionMovie: 0_i32,
                BriefingText: [(0 as c_char); 1024],
                TransitTheme: (0 as c_char),
                PlayerHouse: (0 as c_char),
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalPalette_112_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalPalette_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalPalette_112_SyncCell<T> {}
unsafe impl<T> Send for OriginalPalette_112_SyncCell<T> {}

unsafe fn __static_init_OriginalPalette_112() -> OriginalPalette_112_SyncCell<PaletteClass> {
    OriginalPalette_112_SyncCell(unsafe {  <PaletteClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_112: std::sync::OnceLock<OriginalPalette_112_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_112_get() -> &'static PaletteClass {
    &OriginalPalette_112.get_or_init(|| unsafe { __static_init_OriginalPalette_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_112_get_mut() -> &'static mut PaletteClass {
    let cell = OriginalPalette_112.get_or_init(|| unsafe { __static_init_OriginalPalette_112() });
    &mut (*(cell as *const OriginalPalette_112_SyncCell<PaletteClass> as *mut OriginalPalette_112_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_113_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_113_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_113_SyncCell<T> {}

unsafe fn __static_init_GamePalette_113() -> GamePalette_113_SyncCell<PaletteClass> {
    GamePalette_113_SyncCell(unsafe {  <PaletteClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static GamePalette_113: std::sync::OnceLock<GamePalette_113_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_113_get() -> &'static PaletteClass {
    &GamePalette_113.get_or_init(|| unsafe { __static_init_GamePalette_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_113_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_113.get_or_init(|| unsafe { __static_init_GamePalette_113() });
    &mut (*(cell as *const GamePalette_113_SyncCell<PaletteClass> as *mut GamePalette_113_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_114_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_114_SyncCell<T> {}
unsafe impl<T> Send for Options_114_SyncCell<T> {}

unsafe fn __static_init_Options_114() -> Options_114_SyncCell<OptionsClass> {
    Options_114_SyncCell(unsafe {  <OptionsClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Options_114: std::sync::OnceLock<Options_114_SyncCell<OptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_114_get() -> &'static OptionsClass {
    &Options_114.get_or_init(|| unsafe { __static_init_Options_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_114_get_mut() -> &'static mut OptionsClass {
    let cell = Options_114.get_or_init(|| unsafe { __static_init_Options_114() });
    &mut (*(cell as *const Options_114_SyncCell<OptionsClass> as *mut Options_114_SyncCell<OptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_115_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_115_SyncCell<T> {}
unsafe impl<T> Send for Theme_115_SyncCell<T> {}

unsafe fn __static_init_Theme_115() -> Theme_115_SyncCell<ThemeClass> {
    Theme_115_SyncCell(unsafe {  <ThemeClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Theme_115: std::sync::OnceLock<Theme_115_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_115_get() -> &'static ThemeClass {
    &Theme_115.get_or_init(|| unsafe { __static_init_Theme_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_115_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_115.get_or_init(|| unsafe { __static_init_Theme_115() });
    &mut (*(cell as *const Theme_115_SyncCell<ThemeClass> as *mut Theme_115_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_116_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_116_SyncCell<T> {}
unsafe impl<T> Send for Session_116_SyncCell<T> {}

unsafe fn __static_init_Session_116() -> Session_116_SyncCell<SessionClass2> {
    Session_116_SyncCell(unsafe { 
        {
            let mut __v: SessionClass2 = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Session_116: std::sync::OnceLock<Session_116_SyncCell<SessionClass2>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_116_get() -> &'static SessionClass2 {
    &Session_116.get_or_init(|| unsafe { __static_init_Session_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_116_get_mut() -> &'static mut SessionClass2 {
    let cell = Session_116.get_or_init(|| unsafe { __static_init_Session_116() });
    &mut (*(cell as *const Session_116_SyncCell<SessionClass2> as *mut Session_116_SyncCell<SessionClass2>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_117_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_117_SyncCell<T> {}
unsafe impl<T> Send for Map_117_SyncCell<T> {}

unsafe fn __static_init_Map_117() -> Map_117_SyncCell<Box<MapClass>> {
    // Boxed by patch_scenario_output.py: MapClass is 524312 bytes; returning it by value through OnceLock overflowed debug test-thread stacks, so zero-initialise in place on the heap.
    let mut boxed: Box<std::mem::MaybeUninit<MapClass>> = Box::new_uninit();
    unsafe { std::ptr::write_bytes(boxed.as_mut_ptr().cast::<MapClass>(), 0, 1); }
    Map_117_SyncCell(unsafe { Box::from_raw(Box::into_raw(boxed) as *mut MapClass) })
}

/// The static, initialised exactly once.
pub static Map_117: std::sync::OnceLock<Map_117_SyncCell<Box<MapClass>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_117_get() -> &'static MapClass {
    &Map_117.get_or_init(|| unsafe { __static_init_Map_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_117_get_mut() -> &'static mut MapClass {
    let cell = Map_117.get_or_init(|| unsafe { __static_init_Map_117() });
    &mut (*(cell as *const Map_117_SyncCell<Box<MapClass>> as *mut Map_117_SyncCell<Box<MapClass>>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_118_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_118_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_118_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_118() -> ColorRemaps_118_SyncCell<[RemapControlType; 32]> {
    ColorRemaps_118_SyncCell(unsafe {  [<RemapControlType>::default(); 32] 
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_118: std::sync::OnceLock<ColorRemaps_118_SyncCell<[RemapControlType; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_118_get() -> &'static [RemapControlType; 32] {
    &ColorRemaps_118.get_or_init(|| unsafe { __static_init_ColorRemaps_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_118_get_mut() -> &'static mut [RemapControlType; 32] {
    let cell = ColorRemaps_118.get_or_init(|| unsafe { __static_init_ColorRemaps_118() });
    &mut (*(cell as *const ColorRemaps_118_SyncCell<[RemapControlType; 32]> as *mut ColorRemaps_118_SyncCell<[RemapControlType; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Triggers_111_SyncCell<T>(T);
impl<T> std::ops::Deref for Triggers_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Triggers_111_SyncCell<T> {}
unsafe impl<T> Send for Triggers_111_SyncCell<T> {}

unsafe fn __static_init_Triggers_111() -> Triggers_111_SyncCell<TriggerHeap> {
    Triggers_111_SyncCell(unsafe { 
        {
            let mut __v: TriggerHeap = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Triggers_111: std::sync::OnceLock<Triggers_111_SyncCell<TriggerHeap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Triggers_111_get() -> &'static TriggerHeap {
    &Triggers_111.get_or_init(|| unsafe { __static_init_Triggers_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Triggers_111_get_mut() -> &'static mut TriggerHeap {
    let cell = Triggers_111.get_or_init(|| unsafe { __static_init_Triggers_111() });
    &mut (*(cell as *const Triggers_111_SyncCell<TriggerHeap> as *mut Triggers_111_SyncCell<TriggerHeap>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Sidebar_109_SyncCell<T>(T);
impl<T> std::ops::Deref for Sidebar_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Sidebar_109_SyncCell<T> {}
unsafe impl<T> Send for Sidebar_109_SyncCell<T> {}

unsafe fn __static_init_Sidebar_109() -> Sidebar_109_SyncCell<SidebarClass> {
    Sidebar_109_SyncCell(unsafe {  <SidebarClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Sidebar_109: std::sync::OnceLock<Sidebar_109_SyncCell<SidebarClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Sidebar_109_get() -> &'static SidebarClass {
    &Sidebar_109.get_or_init(|| unsafe { __static_init_Sidebar_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Sidebar_109_get_mut() -> &'static mut SidebarClass {
    let cell = Sidebar_109.get_or_init(|| unsafe { __static_init_Sidebar_109() });
    &mut (*(cell as *const Sidebar_109_SyncCell<SidebarClass> as *mut Sidebar_109_SyncCell<SidebarClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RequiredCD_129_SyncCell<T>(T);
impl<T> std::ops::Deref for RequiredCD_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RequiredCD_129_SyncCell<T> {}
unsafe impl<T> Send for RequiredCD_129_SyncCell<T> {}

unsafe fn __static_init_RequiredCD_129() -> RequiredCD_129_SyncCell<i32> {
    RequiredCD_129_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static RequiredCD_129: std::sync::OnceLock<RequiredCD_129_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_129_get() -> &'static i32 {
    &RequiredCD_129.get_or_init(|| unsafe { __static_init_RequiredCD_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_129_get_mut() -> &'static mut i32 {
    let cell = RequiredCD_129.get_or_init(|| unsafe { __static_init_RequiredCD_129() });
    &mut (*(cell as *const RequiredCD_129_SyncCell<i32> as *mut RequiredCD_129_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTanyaDead_130_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTanyaDead_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTanyaDead_130_SyncCell<T> {}
unsafe impl<T> Send for IsTanyaDead_130_SyncCell<T> {}

unsafe fn __static_init_IsTanyaDead_130() -> IsTanyaDead_130_SyncCell<i32> {
    IsTanyaDead_130_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static IsTanyaDead_130: std::sync::OnceLock<IsTanyaDead_130_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTanyaDead_130_get() -> &'static i32 {
    &IsTanyaDead_130.get_or_init(|| unsafe { __static_init_IsTanyaDead_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTanyaDead_130_get_mut() -> &'static mut i32 {
    let cell = IsTanyaDead_130.get_or_init(|| unsafe { __static_init_IsTanyaDead_130() });
    &mut (*(cell as *const IsTanyaDead_130_SyncCell<i32> as *mut IsTanyaDead_130_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SaveTanya_131_SyncCell<T>(T);
impl<T> std::ops::Deref for SaveTanya_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SaveTanya_131_SyncCell<T> {}
unsafe impl<T> Send for SaveTanya_131_SyncCell<T> {}

unsafe fn __static_init_SaveTanya_131() -> SaveTanya_131_SyncCell<i32> {
    SaveTanya_131_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static SaveTanya_131: std::sync::OnceLock<SaveTanya_131_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SaveTanya_131_get() -> &'static i32 {
    &SaveTanya_131.get_or_init(|| unsafe { __static_init_SaveTanya_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SaveTanya_131_get_mut() -> &'static mut i32 {
    let cell = SaveTanya_131.get_or_init(|| unsafe { __static_init_SaveTanya_131() });
    &mut (*(cell as *const SaveTanya_131_SyncCell<i32> as *mut SaveTanya_131_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_132_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_132_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_132_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_132() -> ScenarioInit_132_SyncCell<i32> {
    ScenarioInit_132_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_132: std::sync::OnceLock<ScenarioInit_132_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_132_get() -> &'static i32 {
    &ScenarioInit_132.get_or_init(|| unsafe { __static_init_ScenarioInit_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_132_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_132.get_or_init(|| unsafe { __static_init_ScenarioInit_132() });
    &mut (*(cell as *const ScenarioInit_132_SyncCell<i32> as *mut ScenarioInit_132_SyncCell<i32>)).0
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
struct SpawnedFromWChat_142_SyncCell<T>(T);
impl<T> std::ops::Deref for SpawnedFromWChat_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpawnedFromWChat_142_SyncCell<T> {}
unsafe impl<T> Send for SpawnedFromWChat_142_SyncCell<T> {}

unsafe fn __static_init_SpawnedFromWChat_142() -> SpawnedFromWChat_142_SyncCell<bool> {
    SpawnedFromWChat_142_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SpawnedFromWChat_142: std::sync::OnceLock<SpawnedFromWChat_142_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpawnedFromWChat_142_get() -> &'static bool {
    &SpawnedFromWChat_142.get_or_init(|| unsafe { __static_init_SpawnedFromWChat_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpawnedFromWChat_142_get_mut() -> &'static mut bool {
    let cell = SpawnedFromWChat_142.get_or_init(|| unsafe { __static_init_SpawnedFromWChat_142() });
    &mut (*(cell as *const SpawnedFromWChat_142_SyncCell<bool> as *mut SpawnedFromWChat_142_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UseGlyphXStartLocations_143_SyncCell<T>(T);
impl<T> std::ops::Deref for UseGlyphXStartLocations_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UseGlyphXStartLocations_143_SyncCell<T> {}
unsafe impl<T> Send for UseGlyphXStartLocations_143_SyncCell<T> {}

unsafe fn __static_init_UseGlyphXStartLocations_143() -> UseGlyphXStartLocations_143_SyncCell<bool> {
    UseGlyphXStartLocations_143_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static UseGlyphXStartLocations_143: std::sync::OnceLock<UseGlyphXStartLocations_143_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UseGlyphXStartLocations_143_get() -> &'static bool {
    &UseGlyphXStartLocations_143.get_or_init(|| unsafe { __static_init_UseGlyphXStartLocations_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UseGlyphXStartLocations_143_get_mut() -> &'static mut bool {
    let cell = UseGlyphXStartLocations_143.get_or_init(|| unsafe { __static_init_UseGlyphXStartLocations_143() });
    &mut (*(cell as *const UseGlyphXStartLocations_143_SyncCell<bool> as *mut UseGlyphXStartLocations_143_SyncCell<bool>)).0
}
pub unsafe fn Display_Briefing_Text_GlyphX_144() {}
pub unsafe fn GlyphX_Assign_Houses_145() {}
pub unsafe fn Text_String_146(mut _a0: i32) -> *mut c_char {
    (*buf_147_get_mut())[(0) as usize] = (0 as c_char);
    return (*buf_147_get_mut()).as_mut_ptr();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buf_147_SyncCell<T>(T);
impl<T> std::ops::Deref for buf_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buf_147_SyncCell<T> {}
unsafe impl<T> Send for buf_147_SyncCell<T> {}

unsafe fn __static_init_buf_147() -> buf_147_SyncCell<[c_char; 2]> {
    buf_147_SyncCell(unsafe {  [(0 as c_char); 2] 
    })
}

/// The static, initialised exactly once.
pub static buf_147: std::sync::OnceLock<buf_147_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buf_147_get() -> &'static [c_char; 2] {
    &buf_147.get_or_init(|| unsafe { __static_init_buf_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buf_147_get_mut() -> &'static mut [c_char; 2] {
    let cell = buf_147.get_or_init(|| unsafe { __static_init_buf_147() });
    &mut (*(cell as *const buf_147_SyncCell<[c_char; 2]> as *mut buf_147_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_40_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_40_SyncCell<T> {}
unsafe impl<T> Send for Scen_40_SyncCell<T> {}

unsafe fn __static_init_Scen_40() -> Scen_40_SyncCell<ScenarioClass> {
    Scen_40_SyncCell(unsafe { 
    {
        let mut __v: ScenarioClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_40: std::sync::OnceLock<Scen_40_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_40_get() -> &'static ScenarioClass {
    &Scen_40.get_or_init(|| unsafe { __static_init_Scen_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_40_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_40.get_or_init(|| unsafe { __static_init_Scen_40() });
    &mut (*(cell as *const Scen_40_SyncCell<ScenarioClass> as *mut Scen_40_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RuleINI_42_SyncCell<T>(T);
impl<T> std::ops::Deref for RuleINI_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RuleINI_42_SyncCell<T> {}
unsafe impl<T> Send for RuleINI_42_SyncCell<T> {}

unsafe fn __static_init_RuleINI_42() -> RuleINI_42_SyncCell<CCINIClass> {
    RuleINI_42_SyncCell(unsafe {  <CCINIClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static RuleINI_42: std::sync::OnceLock<RuleINI_42_SyncCell<CCINIClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RuleINI_42_get() -> &'static CCINIClass {
    &RuleINI_42.get_or_init(|| unsafe { __static_init_RuleINI_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RuleINI_42_get_mut() -> &'static mut CCINIClass {
    let cell = RuleINI_42.get_or_init(|| unsafe { __static_init_RuleINI_42() });
    &mut (*(cell as *const RuleINI_42_SyncCell<CCINIClass> as *mut RuleINI_42_SyncCell<CCINIClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_43_SyncCell<T> {}
unsafe impl<T> Send for Rule_43_SyncCell<T> {}

unsafe fn __static_init_Rule_43() -> Rule_43_SyncCell<RulesClass> {
    Rule_43_SyncCell(unsafe { 
    {
        let mut __v: RulesClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_43: std::sync::OnceLock<Rule_43_SyncCell<RulesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_43_get() -> &'static RulesClass {
    &Rule_43.get_or_init(|| unsafe { __static_init_Rule_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_43_get_mut() -> &'static mut RulesClass {
    let cell = Rule_43.get_or_init(|| unsafe { __static_init_Rule_43() });
    &mut (*(cell as *const Rule_43_SyncCell<RulesClass> as *mut Rule_43_SyncCell<RulesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_44_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_44_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_44_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_44() -> VisiblePage_44_SyncCell<GraphicBufferClass> {
    VisiblePage_44_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VisiblePage_44: std::sync::OnceLock<VisiblePage_44_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_44_get() -> &'static GraphicBufferClass {
    &VisiblePage_44.get_or_init(|| unsafe { __static_init_VisiblePage_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_44_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_44.get_or_init(|| unsafe { __static_init_VisiblePage_44() });
    &mut (*(cell as *const VisiblePage_44_SyncCell<GraphicBufferClass> as *mut VisiblePage_44_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_45_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_45_SyncCell<T> {}
unsafe impl<T> Send for HidPage_45_SyncCell<T> {}

unsafe fn __static_init_HidPage_45() -> HidPage_45_SyncCell<GraphicBufferClass> {
    HidPage_45_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_45: std::sync::OnceLock<HidPage_45_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_45_get() -> &'static GraphicBufferClass {
    &HidPage_45.get_or_init(|| unsafe { __static_init_HidPage_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_45_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_45.get_or_init(|| unsafe { __static_init_HidPage_45() });
    &mut (*(cell as *const HidPage_45_SyncCell<GraphicBufferClass> as *mut HidPage_45_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenPage_46_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenPage_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenPage_46_SyncCell<T> {}
unsafe impl<T> Send for SeenPage_46_SyncCell<T> {}

unsafe fn __static_init_SeenPage_46() -> SeenPage_46_SyncCell<GraphicBufferClass> {
    SeenPage_46_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenPage_46: std::sync::OnceLock<SeenPage_46_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_46_get() -> &'static GraphicBufferClass {
    &SeenPage_46.get_or_init(|| unsafe { __static_init_SeenPage_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_46_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenPage_46.get_or_init(|| unsafe { __static_init_SeenPage_46() });
    &mut (*(cell as *const SeenPage_46_SyncCell<GraphicBufferClass> as *mut SeenPage_46_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_47_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_47_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_47_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_47() -> SeenBuff_47_SyncCell<GraphicBufferClass> {
    SeenBuff_47_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_47: std::sync::OnceLock<SeenBuff_47_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_47_get() -> &'static GraphicBufferClass {
    &SeenBuff_47.get_or_init(|| unsafe { __static_init_SeenBuff_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_47_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_47.get_or_init(|| unsafe { __static_init_SeenBuff_47() });
    &mut (*(cell as *const SeenBuff_47_SyncCell<GraphicBufferClass> as *mut SeenBuff_47_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlackPalette_48_SyncCell<T>(T);
impl<T> std::ops::Deref for BlackPalette_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlackPalette_48_SyncCell<T> {}
unsafe impl<T> Send for BlackPalette_48_SyncCell<T> {}

unsafe fn __static_init_BlackPalette_48() -> BlackPalette_48_SyncCell<GraphicBufferClass> {
    BlackPalette_48_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BlackPalette_48: std::sync::OnceLock<BlackPalette_48_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_48_get() -> &'static GraphicBufferClass {
    &BlackPalette_48.get_or_init(|| unsafe { __static_init_BlackPalette_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_48_get_mut() -> &'static mut GraphicBufferClass {
    let cell = BlackPalette_48.get_or_init(|| unsafe { __static_init_BlackPalette_48() });
    &mut (*(cell as *const BlackPalette_48_SyncCell<GraphicBufferClass> as *mut BlackPalette_48_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_49_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_49_SyncCell<T> {}

unsafe fn __static_init_Keyboard_49() -> Keyboard_49_SyncCell<*mut KeyboardClass> {
    Keyboard_49_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Keyboard_49: std::sync::OnceLock<Keyboard_49_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_49_get() -> &'static *mut KeyboardClass {
    &Keyboard_49.get_or_init(|| unsafe { __static_init_Keyboard_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_49_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_49.get_or_init(|| unsafe { __static_init_Keyboard_49() });
    &mut (*(cell as *const Keyboard_49_SyncCell<*mut KeyboardClass> as *mut Keyboard_49_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_55_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_55_SyncCell<T> {}
unsafe impl<T> Send for GameActive_55_SyncCell<T> {}

unsafe fn __static_init_GameActive_55() -> GameActive_55_SyncCell<i32> {
    GameActive_55_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static GameActive_55: std::sync::OnceLock<GameActive_55_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_55_get() -> &'static i32 {
    &GameActive_55.get_or_init(|| unsafe { __static_init_GameActive_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_55_get_mut() -> &'static mut i32 {
    let cell = GameActive_55.get_or_init(|| unsafe { __static_init_GameActive_55() });
    &mut (*(cell as *const GameActive_55_SyncCell<i32> as *mut GameActive_55_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_56_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_56_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_56_SyncCell<T> {}

unsafe fn __static_init_FontHeight_56() -> FontHeight_56_SyncCell<i32> {
    FontHeight_56_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static FontHeight_56: std::sync::OnceLock<FontHeight_56_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_56_get() -> &'static i32 {
    &FontHeight_56.get_or_init(|| unsafe { __static_init_FontHeight_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_56_get_mut() -> &'static mut i32 {
    let cell = FontHeight_56.get_or_init(|| unsafe { __static_init_FontHeight_56() });
    &mut (*(cell as *const FontHeight_56_SyncCell<i32> as *mut FontHeight_56_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontYSpacing_57_SyncCell<T>(T);
impl<T> std::ops::Deref for FontYSpacing_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontYSpacing_57_SyncCell<T> {}
unsafe impl<T> Send for FontYSpacing_57_SyncCell<T> {}

unsafe fn __static_init_FontYSpacing_57() -> FontYSpacing_57_SyncCell<i32> {
    FontYSpacing_57_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static FontYSpacing_57: std::sync::OnceLock<FontYSpacing_57_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_57_get() -> &'static i32 {
    &FontYSpacing_57.get_or_init(|| unsafe { __static_init_FontYSpacing_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_57_get_mut() -> &'static mut i32 {
    let cell = FontYSpacing_57.get_or_init(|| unsafe { __static_init_FontYSpacing_57() });
    &mut (*(cell as *const FontYSpacing_57_SyncCell<i32> as *mut FontYSpacing_57_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountDownTimer_58_SyncCell<T>(T);
impl<T> std::ops::Deref for CountDownTimer_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountDownTimer_58_SyncCell<T> {}
unsafe impl<T> Send for CountDownTimer_58_SyncCell<T> {}

unsafe fn __static_init_CountDownTimer_58() -> CountDownTimer_58_SyncCell<i32> {
    CountDownTimer_58_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static CountDownTimer_58: std::sync::OnceLock<CountDownTimer_58_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountDownTimer_58_get() -> &'static i32 {
    &CountDownTimer_58.get_or_init(|| unsafe { __static_init_CountDownTimer_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountDownTimer_58_get_mut() -> &'static mut i32 {
    let cell = CountDownTimer_58.get_or_init(|| unsafe { __static_init_CountDownTimer_58() });
    &mut (*(cell as *const CountDownTimer_58_SyncCell<i32> as *mut CountDownTimer_58_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioCRC_59_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioCRC_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioCRC_59_SyncCell<T> {}
unsafe impl<T> Send for ScenarioCRC_59_SyncCell<T> {}

unsafe fn __static_init_ScenarioCRC_59() -> ScenarioCRC_59_SyncCell<i32> {
    ScenarioCRC_59_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ScenarioCRC_59: std::sync::OnceLock<ScenarioCRC_59_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioCRC_59_get() -> &'static i32 {
    &ScenarioCRC_59.get_or_init(|| unsafe { __static_init_ScenarioCRC_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioCRC_59_get_mut() -> &'static mut i32 {
    let cell = ScenarioCRC_59.get_or_init(|| unsafe { __static_init_ScenarioCRC_59() });
    &mut (*(cell as *const ScenarioCRC_59_SyncCell<i32> as *mut ScenarioCRC_59_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VQName_60_SyncCell<T>(T);
impl<T> std::ops::Deref for VQName_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VQName_60_SyncCell<T> {}
unsafe impl<T> Send for VQName_60_SyncCell<T> {}

unsafe fn __static_init_VQName_60() -> VQName_60_SyncCell<[*mut c_char; 256]> {
    VQName_60_SyncCell(unsafe {  [std::ptr::null_mut(); 256] 
    })
}

/// The static, initialised exactly once.
pub static VQName_60: std::sync::OnceLock<VQName_60_SyncCell<[*mut c_char; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VQName_60_get() -> &'static [*mut c_char; 256] {
    &VQName_60.get_or_init(|| unsafe { __static_init_VQName_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VQName_60_get_mut() -> &'static mut [*mut c_char; 256] {
    let cell = VQName_60.get_or_init(|| unsafe { __static_init_VQName_60() });
    &mut (*(cell as *const VQName_60_SyncCell<[*mut c_char; 256]> as *mut VQName_60_SyncCell<[*mut c_char; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_88_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_88_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_88_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_88() -> PlayerPtr_88_SyncCell<*mut HouseClass> {
    PlayerPtr_88_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_88: std::sync::OnceLock<PlayerPtr_88_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_88_get() -> &'static *mut HouseClass {
    &PlayerPtr_88.get_or_init(|| unsafe { __static_init_PlayerPtr_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_88_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_88.get_or_init(|| unsafe { __static_init_PlayerPtr_88() });
    &mut (*(cell as *const PlayerPtr_88_SyncCell<*mut HouseClass> as *mut PlayerPtr_88_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_91_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_91_SyncCell<T> {}
unsafe impl<T> Send for Buildings_91_SyncCell<T> {}

unsafe fn __static_init_Buildings_91() -> Buildings_91_SyncCell<HeapStub_BuildingClass_ptr_> {
    Buildings_91_SyncCell(unsafe { 
        {
            let mut __v: HeapStub_BuildingClass_ptr_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Buildings_91: std::sync::OnceLock<Buildings_91_SyncCell<HeapStub_BuildingClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_91_get() -> &'static HeapStub_BuildingClass_ptr_ {
    &Buildings_91.get_or_init(|| unsafe { __static_init_Buildings_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_91_get_mut() -> &'static mut HeapStub_BuildingClass_ptr_ {
    let cell = Buildings_91.get_or_init(|| unsafe { __static_init_Buildings_91() });
    &mut (*(cell as *const Buildings_91_SyncCell<HeapStub_BuildingClass_ptr_> as *mut Buildings_91_SyncCell<HeapStub_BuildingClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_92_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_92_SyncCell<T> {}
unsafe impl<T> Send for Units_92_SyncCell<T> {}

unsafe fn __static_init_Units_92() -> Units_92_SyncCell<HeapStub_UnitClass_ptr_> {
    Units_92_SyncCell(unsafe { 
        {
            let mut __v: HeapStub_UnitClass_ptr_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Units_92: std::sync::OnceLock<Units_92_SyncCell<HeapStub_UnitClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_92_get() -> &'static HeapStub_UnitClass_ptr_ {
    &Units_92.get_or_init(|| unsafe { __static_init_Units_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_92_get_mut() -> &'static mut HeapStub_UnitClass_ptr_ {
    let cell = Units_92.get_or_init(|| unsafe { __static_init_Units_92() });
    &mut (*(cell as *const Units_92_SyncCell<HeapStub_UnitClass_ptr_> as *mut Units_92_SyncCell<HeapStub_UnitClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_93_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_93_SyncCell<T> {}
unsafe impl<T> Send for Infantry_93_SyncCell<T> {}

unsafe fn __static_init_Infantry_93() -> Infantry_93_SyncCell<HeapStub_InfantryClass_ptr_> {
    Infantry_93_SyncCell(unsafe { 
        {
            let mut __v: HeapStub_InfantryClass_ptr_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Infantry_93: std::sync::OnceLock<Infantry_93_SyncCell<HeapStub_InfantryClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_93_get() -> &'static HeapStub_InfantryClass_ptr_ {
    &Infantry_93.get_or_init(|| unsafe { __static_init_Infantry_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_93_get_mut() -> &'static mut HeapStub_InfantryClass_ptr_ {
    let cell = Infantry_93.get_or_init(|| unsafe { __static_init_Infantry_93() });
    &mut (*(cell as *const Infantry_93_SyncCell<HeapStub_InfantryClass_ptr_> as *mut Infantry_93_SyncCell<HeapStub_InfantryClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Vessels_94_SyncCell<T>(T);
impl<T> std::ops::Deref for Vessels_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Vessels_94_SyncCell<T> {}
unsafe impl<T> Send for Vessels_94_SyncCell<T> {}

unsafe fn __static_init_Vessels_94() -> Vessels_94_SyncCell<HeapStub_VesselClass_ptr_> {
    Vessels_94_SyncCell(unsafe { 
        {
            let mut __v: HeapStub_VesselClass_ptr_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Vessels_94: std::sync::OnceLock<Vessels_94_SyncCell<HeapStub_VesselClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Vessels_94_get() -> &'static HeapStub_VesselClass_ptr_ {
    &Vessels_94.get_or_init(|| unsafe { __static_init_Vessels_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Vessels_94_get_mut() -> &'static mut HeapStub_VesselClass_ptr_ {
    let cell = Vessels_94.get_or_init(|| unsafe { __static_init_Vessels_94() });
    &mut (*(cell as *const Vessels_94_SyncCell<HeapStub_VesselClass_ptr_> as *mut Vessels_94_SyncCell<HeapStub_VesselClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_95_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_95_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_95_SyncCell<T> {}

unsafe fn __static_init_Aircraft_95() -> Aircraft_95_SyncCell<HeapStub_AircraftClass_ptr_> {
    Aircraft_95_SyncCell(unsafe { 
        {
            let mut __v: HeapStub_AircraftClass_ptr_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Aircraft_95: std::sync::OnceLock<Aircraft_95_SyncCell<HeapStub_AircraftClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_95_get() -> &'static HeapStub_AircraftClass_ptr_ {
    &Aircraft_95.get_or_init(|| unsafe { __static_init_Aircraft_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_95_get_mut() -> &'static mut HeapStub_AircraftClass_ptr_ {
    let cell = Aircraft_95.get_or_init(|| unsafe { __static_init_Aircraft_95() });
    &mut (*(cell as *const Aircraft_95_SyncCell<HeapStub_AircraftClass_ptr_> as *mut Aircraft_95_SyncCell<HeapStub_AircraftClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Houses_96_SyncCell<T>(T);
impl<T> std::ops::Deref for Houses_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Houses_96_SyncCell<T> {}
unsafe impl<T> Send for Houses_96_SyncCell<T> {}

unsafe fn __static_init_Houses_96() -> Houses_96_SyncCell<HeapStub_HouseClass_ptr_> {
    Houses_96_SyncCell(unsafe { 
        {
            let mut __v: HeapStub_HouseClass_ptr_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Houses_96: std::sync::OnceLock<Houses_96_SyncCell<HeapStub_HouseClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Houses_96_get() -> &'static HeapStub_HouseClass_ptr_ {
    &Houses_96.get_or_init(|| unsafe { __static_init_Houses_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Houses_96_get_mut() -> &'static mut HeapStub_HouseClass_ptr_ {
    let cell = Houses_96.get_or_init(|| unsafe { __static_init_Houses_96() });
    &mut (*(cell as *const Houses_96_SyncCell<HeapStub_HouseClass_ptr_> as *mut Houses_96_SyncCell<HeapStub_HouseClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTypes_97_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTypes_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTypes_97_SyncCell<T> {}
unsafe impl<T> Send for TriggerTypes_97_SyncCell<T> {}

unsafe fn __static_init_TriggerTypes_97() -> TriggerTypes_97_SyncCell<HeapStub_TriggerTypeClass_ptr_> {
    TriggerTypes_97_SyncCell(unsafe { 
        {
            let mut __v: HeapStub_TriggerTypeClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TriggerTypes_97: std::sync::OnceLock<TriggerTypes_97_SyncCell<HeapStub_TriggerTypeClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_97_get() -> &'static HeapStub_TriggerTypeClass_ptr_ {
    &TriggerTypes_97.get_or_init(|| unsafe { __static_init_TriggerTypes_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_97_get_mut() -> &'static mut HeapStub_TriggerTypeClass_ptr_ {
    let cell = TriggerTypes_97.get_or_init(|| unsafe { __static_init_TriggerTypes_97() });
    &mut (*(cell as *const TriggerTypes_97_SyncCell<HeapStub_TriggerTypeClass_ptr_> as *mut TriggerTypes_97_SyncCell<HeapStub_TriggerTypeClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InfantryTypes_98_SyncCell<T>(T);
impl<T> std::ops::Deref for InfantryTypes_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InfantryTypes_98_SyncCell<T> {}
unsafe impl<T> Send for InfantryTypes_98_SyncCell<T> {}

unsafe fn __static_init_InfantryTypes_98() -> InfantryTypes_98_SyncCell<HeapStub_InfantryTypeClass_ptr_> {
    InfantryTypes_98_SyncCell(unsafe { 
        {
            let mut __v: HeapStub_InfantryTypeClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static InfantryTypes_98: std::sync::OnceLock<InfantryTypes_98_SyncCell<HeapStub_InfantryTypeClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_98_get() -> &'static HeapStub_InfantryTypeClass_ptr_ {
    &InfantryTypes_98.get_or_init(|| unsafe { __static_init_InfantryTypes_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_98_get_mut() -> &'static mut HeapStub_InfantryTypeClass_ptr_ {
    let cell = InfantryTypes_98.get_or_init(|| unsafe { __static_init_InfantryTypes_98() });
    &mut (*(cell as *const InfantryTypes_98_SyncCell<HeapStub_InfantryTypeClass_ptr_> as *mut InfantryTypes_98_SyncCell<HeapStub_InfantryTypeClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapTriggers_99_SyncCell<T>(T);
impl<T> std::ops::Deref for MapTriggers_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapTriggers_99_SyncCell<T> {}
unsafe impl<T> Send for MapTriggers_99_SyncCell<T> {}

unsafe fn __static_init_MapTriggers_99() -> MapTriggers_99_SyncCell<TriggerListStub> {
    MapTriggers_99_SyncCell(unsafe {  <TriggerListStub>::default() 
    })
}

/// The static, initialised exactly once.
pub static MapTriggers_99: std::sync::OnceLock<MapTriggers_99_SyncCell<TriggerListStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapTriggers_99_get() -> &'static TriggerListStub {
    &MapTriggers_99.get_or_init(|| unsafe { __static_init_MapTriggers_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapTriggers_99_get_mut() -> &'static mut TriggerListStub {
    let cell = MapTriggers_99.get_or_init(|| unsafe { __static_init_MapTriggers_99() });
    &mut (*(cell as *const MapTriggers_99_SyncCell<TriggerListStub> as *mut MapTriggers_99_SyncCell<TriggerListStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicTriggers_100_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicTriggers_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicTriggers_100_SyncCell<T> {}
unsafe impl<T> Send for LogicTriggers_100_SyncCell<T> {}

unsafe fn __static_init_LogicTriggers_100() -> LogicTriggers_100_SyncCell<TriggerListStub> {
    LogicTriggers_100_SyncCell(unsafe {  <TriggerListStub>::default() 
    })
}

/// The static, initialised exactly once.
pub static LogicTriggers_100: std::sync::OnceLock<LogicTriggers_100_SyncCell<TriggerListStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicTriggers_100_get() -> &'static TriggerListStub {
    &LogicTriggers_100.get_or_init(|| unsafe { __static_init_LogicTriggers_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicTriggers_100_get_mut() -> &'static mut TriggerListStub {
    let cell = LogicTriggers_100.get_or_init(|| unsafe { __static_init_LogicTriggers_100() });
    &mut (*(cell as *const LogicTriggers_100_SyncCell<TriggerListStub> as *mut LogicTriggers_100_SyncCell<TriggerListStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTriggers_101_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTriggers_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTriggers_101_SyncCell<T> {}
unsafe impl<T> Send for HouseTriggers_101_SyncCell<T> {}

unsafe fn __static_init_HouseTriggers_101() -> HouseTriggers_101_SyncCell<[TriggerListStub; 32]> {
    HouseTriggers_101_SyncCell(unsafe {  [<TriggerListStub>::default(); 32] 
    })
}

/// The static, initialised exactly once.
pub static HouseTriggers_101: std::sync::OnceLock<HouseTriggers_101_SyncCell<[TriggerListStub; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTriggers_101_get() -> &'static [TriggerListStub; 32] {
    &HouseTriggers_101.get_or_init(|| unsafe { __static_init_HouseTriggers_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTriggers_101_get_mut() -> &'static mut [TriggerListStub; 32] {
    let cell = HouseTriggers_101.get_or_init(|| unsafe { __static_init_HouseTriggers_101() });
    &mut (*(cell as *const HouseTriggers_101_SyncCell<[TriggerListStub; 32]> as *mut HouseTriggers_101_SyncCell<[TriggerListStub; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Carryover_103_SyncCell<T>(T);
impl<T> std::ops::Deref for Carryover_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Carryover_103_SyncCell<T> {}
unsafe impl<T> Send for Carryover_103_SyncCell<T> {}

unsafe fn __static_init_Carryover_103() -> Carryover_103_SyncCell<*mut CarryoverClass> {
    Carryover_103_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Carryover_103: std::sync::OnceLock<Carryover_103_SyncCell<*mut CarryoverClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Carryover_103_get() -> &'static *mut CarryoverClass {
    &Carryover_103.get_or_init(|| unsafe { __static_init_Carryover_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Carryover_103_get_mut() -> &'static mut *mut CarryoverClass {
    let cell = Carryover_103.get_or_init(|| unsafe { __static_init_Carryover_103() });
    &mut (*(cell as *const Carryover_103_SyncCell<*mut CarryoverClass> as *mut Carryover_103_SyncCell<*mut CarryoverClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_79_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_79_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_79_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_79() -> AllSurfaces_79_SyncCell<SurfacesRec> {
    AllSurfaces_79_SyncCell(unsafe { 
        {
            let mut __v: SurfacesRec = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_79: std::sync::OnceLock<AllSurfaces_79_SyncCell<SurfacesRec>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_79_get() -> &'static SurfacesRec {
    &AllSurfaces_79.get_or_init(|| unsafe { __static_init_AllSurfaces_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_79_get_mut() -> &'static mut SurfacesRec {
    let cell = AllSurfaces_79.get_or_init(|| unsafe { __static_init_AllSurfaces_79() });
    &mut (*(cell as *const AllSurfaces_79_SyncCell<SurfacesRec> as *mut AllSurfaces_79_SyncCell<SurfacesRec>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Score_80_SyncCell<T>(T);
impl<T> std::ops::Deref for Score_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Score_80_SyncCell<T> {}
unsafe impl<T> Send for Score_80_SyncCell<T> {}

unsafe fn __static_init_Score_80() -> Score_80_SyncCell<ScoreRec> {
    Score_80_SyncCell(unsafe {  <ScoreRec>::default() 
    })
}

/// The static, initialised exactly once.
pub static Score_80: std::sync::OnceLock<Score_80_SyncCell<ScoreRec>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Score_80_get() -> &'static ScoreRec {
    &Score_80.get_or_init(|| unsafe { __static_init_Score_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Score_80_get_mut() -> &'static mut ScoreRec {
    let cell = Score_80.get_or_init(|| unsafe { __static_init_Score_80() });
    &mut (*(cell as *const Score_80_SyncCell<ScoreRec> as *mut Score_80_SyncCell<ScoreRec>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Base_81_SyncCell<T>(T);
impl<T> std::ops::Deref for Base_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Base_81_SyncCell<T> {}
unsafe impl<T> Send for Base_81_SyncCell<T> {}

unsafe fn __static_init_Base_81() -> Base_81_SyncCell<BaseRec> {
    Base_81_SyncCell(unsafe {  <BaseRec>::default() 
    })
}

/// The static, initialised exactly once.
pub static Base_81: std::sync::OnceLock<Base_81_SyncCell<BaseRec>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Base_81_get() -> &'static BaseRec {
    &Base_81.get_or_init(|| unsafe { __static_init_Base_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Base_81_get_mut() -> &'static mut BaseRec {
    let cell = Base_81.get_or_init(|| unsafe { __static_init_Base_81() });
    &mut (*(cell as *const Base_81_SyncCell<BaseRec> as *mut Base_81_SyncCell<BaseRec>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_82_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_82_SyncCell<T> {}
unsafe impl<T> Send for Logic_82_SyncCell<T> {}

unsafe fn __static_init_Logic_82() -> Logic_82_SyncCell<LogicRec> {
    Logic_82_SyncCell(unsafe {  <LogicRec>::default() 
    })
}

/// The static, initialised exactly once.
pub static Logic_82: std::sync::OnceLock<Logic_82_SyncCell<LogicRec>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_82_get() -> &'static LogicRec {
    &Logic_82.get_or_init(|| unsafe { __static_init_Logic_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_82_get_mut() -> &'static mut LogicRec {
    let cell = Logic_82.get_or_init(|| unsafe { __static_init_Logic_82() });
    &mut (*(cell as *const Logic_82_SyncCell<LogicRec> as *mut Logic_82_SyncCell<LogicRec>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_83_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_83_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_83_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_83() -> CurrentObject_83_SyncCell<CurrentObjectRec> {
    CurrentObject_83_SyncCell(unsafe {  <CurrentObjectRec>::default() 
    })
}

/// The static, initialised exactly once.
pub static CurrentObject_83: std::sync::OnceLock<CurrentObject_83_SyncCell<CurrentObjectRec>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_83_get() -> &'static CurrentObjectRec {
    &CurrentObject_83.get_or_init(|| unsafe { __static_init_CurrentObject_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_83_get_mut() -> &'static mut CurrentObjectRec {
    let cell = CurrentObject_83.get_or_init(|| unsafe { __static_init_CurrentObject_83() });
    &mut (*(cell as *const CurrentObject_83_SyncCell<CurrentObjectRec> as *mut CurrentObject_83_SyncCell<CurrentObjectRec>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_84_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_84_SyncCell<T> {}
unsafe impl<T> Send for Special_84_SyncCell<T> {}

unsafe fn __static_init_Special_84() -> Special_84_SyncCell<SpecialRec> {
    Special_84_SyncCell(unsafe { 
    {
        let mut __v: SpecialRec = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Special_84: std::sync::OnceLock<Special_84_SyncCell<SpecialRec>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_84_get() -> &'static SpecialRec {
    &Special_84.get_or_init(|| unsafe { __static_init_Special_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_84_get_mut() -> &'static mut SpecialRec {
    let cell = Special_84.get_or_init(|| unsafe { __static_init_Special_84() });
    &mut (*(cell as *const Special_84_SyncCell<SpecialRec> as *mut Special_84_SyncCell<SpecialRec>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_85_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_85_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_85_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_85() -> Debug_Map_85_SyncCell<bool> {
    Debug_Map_85_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_85: std::sync::OnceLock<Debug_Map_85_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_85_get() -> &'static bool {
    &Debug_Map_85.get_or_init(|| unsafe { __static_init_Debug_Map_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_85_get_mut() -> &'static mut bool {
    let cell = Debug_Map_85.get_or_init(|| unsafe { __static_init_Debug_Map_85() });
    &mut (*(cell as *const Debug_Map_85_SyncCell<bool> as *mut Debug_Map_85_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ShapeBuffer_139_SyncCell<T>(T);
impl<T> std::ops::Deref for _ShapeBuffer_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ShapeBuffer_139_SyncCell<T> {}
unsafe impl<T> Send for _ShapeBuffer_139_SyncCell<T> {}

unsafe fn __static_init__ShapeBuffer_139() -> _ShapeBuffer_139_SyncCell<[c_char; 2048]> {
    _ShapeBuffer_139_SyncCell(unsafe {  [(0 as c_char); 2048] 
    })
}

/// The static, initialised exactly once.
pub static _ShapeBuffer_139: std::sync::OnceLock<_ShapeBuffer_139_SyncCell<[c_char; 2048]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_139_get() -> &'static [c_char; 2048] {
    &_ShapeBuffer_139.get_or_init(|| unsafe { __static_init__ShapeBuffer_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_139_get_mut() -> &'static mut [c_char; 2048] {
    let cell = _ShapeBuffer_139.get_or_init(|| unsafe { __static_init__ShapeBuffer_139() });
    &mut (*(cell as *const _ShapeBuffer_139_SyncCell<[c_char; 2048]> as *mut _ShapeBuffer_139_SyncCell<[c_char; 2048]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_140_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_140_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_140_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_140() -> BuildLevel_140_SyncCell<i32> {
    BuildLevel_140_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_140: std::sync::OnceLock<BuildLevel_140_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_140_get() -> &'static i32 {
    &BuildLevel_140.get_or_init(|| unsafe { __static_init_BuildLevel_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_140_get_mut() -> &'static mut i32 {
    let cell = BuildLevel_140.get_or_init(|| unsafe { __static_init_BuildLevel_140() });
    &mut (*(cell as *const BuildLevel_140_SyncCell<i32> as *mut BuildLevel_140_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_54_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_54_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_54_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_54() -> RunningAsDLL_54_SyncCell<bool> {
    RunningAsDLL_54_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_54: std::sync::OnceLock<RunningAsDLL_54_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_54_get() -> &'static bool {
    &RunningAsDLL_54.get_or_init(|| unsafe { __static_init_RunningAsDLL_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_54_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_54.get_or_init(|| unsafe { __static_init_RunningAsDLL_54() });
    &mut (*(cell as *const RunningAsDLL_54_SyncCell<bool> as *mut RunningAsDLL_54_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewINIFormat_74_SyncCell<T>(T);
impl<T> std::ops::Deref for NewINIFormat_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewINIFormat_74_SyncCell<T> {}
unsafe impl<T> Send for NewINIFormat_74_SyncCell<T> {}

unsafe fn __static_init_NewINIFormat_74() -> NewINIFormat_74_SyncCell<i32> {
    NewINIFormat_74_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static NewINIFormat_74: std::sync::OnceLock<NewINIFormat_74_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_74_get() -> &'static i32 {
    &NewINIFormat_74.get_or_init(|| unsafe { __static_init_NewINIFormat_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_74_get_mut() -> &'static mut i32 {
    let cell = NewINIFormat_74.get_or_init(|| unsafe { __static_init_NewINIFormat_74() });
    &mut (*(cell as *const NewINIFormat_74_SyncCell<i32> as *mut NewINIFormat_74_SyncCell<i32>)).0
}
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
#[derive(Copy, Clone)]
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _build_tech_41_SyncCell<T>(T);
impl<T> std::ops::Deref for _build_tech_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _build_tech_41_SyncCell<T> {}
unsafe impl<T> Send for _build_tech_41_SyncCell<T> {}

unsafe fn __static_init__build_tech_41() -> _build_tech_41_SyncCell<[i32; 11]> {
    _build_tech_41_SyncCell(unsafe {  [2, 2, 4, 5, 7, 8, 9, 10, 11, 12, 13] 
    })
}

/// The static, initialised exactly once.
pub static _build_tech_41: std::sync::OnceLock<_build_tech_41_SyncCell<[i32; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _build_tech_41_get() -> &'static [i32; 11] {
    &_build_tech_41.get_or_init(|| unsafe { __static_init__build_tech_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _build_tech_41_get_mut() -> &'static mut [i32; 11] {
    let cell = _build_tech_41.get_or_init(|| unsafe { __static_init__build_tech_41() });
    &mut (*(cell as *const _build_tech_41_SyncCell<[i32; 11]> as *mut _build_tech_41_SyncCell<[i32; 11]>)).0
}
impl ScenarioClass {

pub unsafe fn construct(this: *mut Self) {
        (*this).Difficulty = DiffType_DIFF_NORMAL;
        (*this).CDifficulty = DiffType_DIFF_NORMAL;
        TTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).MissionTimer, 0);
        {
            let sr = (*Rule_43_get_mut()).ShroudRate;
            let v = operator_mul_1(900, &sr);
            CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).ShroudTimer, v);
        }
        (*this).Scenario = 1;
        (*this).Theater = TheaterType_THEATER_TEMPERATE;
        (*this).IntroMovie = VQType_VQ_NONE;
        (*this).BriefMovie = VQType_VQ_NONE;
        (*this).WinMovie = VQType_VQ_NONE;
        (*this).WinMovie2 = VQType_VQ_NONE;
        (*this).WinMovie3 = VQType_VQ_NONE;
        (*this).WinMovie4 = VQType_VQ_NONE;
        (*this).LoseMovie = VQType_VQ_NONE;
        (*this).ActionMovie = VQType_VQ_NONE;
        (*this).TransitTheme = ThemeType_THEME_NONE;
        (*this).PlayerHouse = HousesType_HOUSE_GREECE;
        (*this).CarryOverPercent = std::mem::zeroed();
        (*this).CarryOverMoney = 0;
        (*this).CarryOverCap = 0;
        (*this).Percent = 0;
        (*this).BridgeCount = 0;
        (*this).CarryOverTimer = 0;
        (*this).IsBridgeChanged = 0;
        (*this).IsGlobalChanged = 0;
        (*this).IsToCarryOver = 0;
        (*this).IsToInherit = 0;
        (*this).IsTanyaEvac = 0;
        (*this).IsFadingBW = 0;
        (*this).IsFadingColor = 0;
        (*this).IsEndOfGame = 0;
        (*this).IsInheritTimer = 0;
        (*this).IsNoSpyPlane = 0;
        (*this).IsSkipScore = 0;
        (*this).IsOneTimeOnly = 0;
        (*this).IsNoMapSel = 0;
        (*this).IsTruckCrate = 0;
        (*this).IsMoneyTiberium = 0;
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).FadeTimer, 0);
        for index in 0..101usize {
            (*this).Waypoint[index] = -1;
        }
        (*this).Description[0] = 0;
        (*this).ScenarioName[0] = 0;
        (*this).BriefingText[0] = 0;
        for flag in (*this).GlobalFlags.iter_mut() {
            *flag = false;
        }
        for view in (*this).Views.iter_mut() {
            *view = 0;
        }
    }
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
pub unsafe fn Do_Fade_AI(this: *mut Self) {
        if ((*this).IsFadingColor != 0) {
            if (unsafe {
                CDTimerClass_FrameTimerClass_::operator_eq(&raw const (*this).FadeTimer, 0)
            }) {
                (*this).IsFadingColor = (false as u32);
            }
            let mut newsat: fixed = {
                let mut __tmp_2: fixed = std::mem::zeroed();
                {
                    let mut __v: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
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
                                        &raw mut (*Options_114_get_mut()),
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
                    let mut __v: fixed = std::mem::zeroed();
                    (unsafe {
                        OptionsClass::Get_Brightness(
                            &raw mut (*Options_114_get_mut()),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                let mut _arg3: fixed = std::mem::zeroed();
                std::ptr::write(&raw mut _arg3, newsat);;
                let mut _arg4: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    (unsafe {
                        OptionsClass::Get_Tint(
                            &raw mut (*Options_114_get_mut()),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                let mut _arg5: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    (unsafe {
                        OptionsClass::Get_Contrast(
                            &raw mut (*Options_114_get_mut()),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                OptionsClass::Adjust_Palette(
                    &raw mut (*Options_114_get_mut()),
                    &mut (*OriginalPalette_112_get_mut()),
                    &mut (*GamePalette_113_get_mut()),
                    &mut _arg2,
                    &mut _arg3,
                    &mut _arg4,
                    &mut _arg5,
                )
            });
            (unsafe {
                PaletteClass::Set_1(
                    &raw mut (*GamePalette_113_get_mut()),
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
                let mut __tmp_3: fixed = std::mem::zeroed();
                {
                    let mut __v: fixed = std::mem::zeroed();
                    (unsafe {
                        let mut _rvalue: fixed = std::mem::zeroed();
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
                                        &raw mut (*Options_114_get_mut()),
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
                    let mut __v: fixed = std::mem::zeroed();
                    (unsafe {
                        OptionsClass::Get_Brightness(
                            &raw mut (*Options_114_get_mut()),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                let mut _arg3: fixed = std::mem::zeroed();
                std::ptr::write(&raw mut _arg3, newsat);;
                let mut _arg4: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    (unsafe {
                        OptionsClass::Get_Tint(
                            &raw mut (*Options_114_get_mut()),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                let mut _arg5: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    (unsafe {
                        OptionsClass::Get_Contrast(
                            &raw mut (*Options_114_get_mut()),
                            &raw mut __v,
                        )
                    });
                    __v
                };
                OptionsClass::Adjust_Palette(
                    &raw mut (*Options_114_get_mut()),
                    &mut (*OriginalPalette_112_get_mut()),
                    &mut (*GamePalette_113_get_mut()),
                    &mut _arg2,
                    &mut _arg3,
                    &mut _arg4,
                    &mut _arg5,
                )
            });
            (unsafe {
                PaletteClass::Set_1(
                    &raw mut (*GamePalette_113_get_mut()),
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
                                &raw mut (*Triggers_111_get_mut()),
                            )
                        }))
                    {
                        'for_body: {
                            let mut tp: *mut TriggerClass = (unsafe {
                                TriggerHeap::Ptr(
                                    &raw mut (*Triggers_111_get_mut()),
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
                                    let mut _arg0: *mut TriggerEventClass = &mut (*tp).Event1;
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
                                    let mut _arg0: *mut TriggerEventClass = &mut (*tp).Event1;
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
pub unsafe fn Set_Scenario_Name_2(
        this: *mut Self,
        mut scenario: i32,
        mut player: ScenarioPlayerEnum,
        mut dir: ScenarioDirEnum,
        mut var: ScenarioVarEnum,
    ) {
        (*this).Scenario = scenario;
        let mut c_player: c_char = (0 as c_char);
        let mut c_dir: c_char = (0 as c_char);
        let mut c_var: c_char = (0 as c_char);
        let mut i: ScenarioVarEnum = (0 as c_char);
        let mut fname: [c_char; 512] = [(0 as c_char); 512];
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
                    c_dir = ('E' as c_char);
                    break 'switch;
                }
                __v if __v == (ScenarioDirEnum_SCEN_DIR_WEST as i32) => {
                    c_dir = ('W' as c_char);
                    break 'switch;
                }
                _ => {
                    c_dir = if (unsafe { Percent_Chance_128(50) }) {
                        ('W' as c_char)
                    } else {
                        ('E' as c_char)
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
                        cnc_sprintf(
                            fname.as_mut_ptr(),
                            c"SC%c%02d%c%c.INI".as_ptr(),
                            Box::new([
                                (c_player as i32).into(),
                                (scenario).into(),
                                (c_dir as i32).into(),
                                ((('A' as c_char) as i32) + (i as i32)).into(),
                            ]),
                        )
                    });
                    if !({
                        let mut __tmp_21: CCFileClass = std::mem::zeroed();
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
                c_var = ('X' as c_char);
            } else {
                c_var = (((('A' as c_char) as i32)
                    + (unsafe { Random_Pick_125(0, ((i as i32) - (1))) }))
                    as c_char);
            }
        } else {
            'switch: {
                match { (var as i32) } {
                    __v if __v == (ScenarioVarEnum_SCEN_VAR_A as i32) => {
                        c_var = ('A' as c_char);
                        break 'switch;
                    }
                    __v if __v == (ScenarioVarEnum_SCEN_VAR_B as i32) => {
                        c_var = ('B' as c_char);
                        break 'switch;
                    }
                    __v if __v == (ScenarioVarEnum_SCEN_VAR_C as i32) => {
                        c_var = ('C' as c_char);
                        break 'switch;
                    }
                    __v if __v == (ScenarioVarEnum_SCEN_VAR_D as i32) => {
                        c_var = ('D' as c_char);
                        break 'switch;
                    }
                    _ => {
                        c_var = ('L' as c_char);
                        break 'switch;
                    }
                }
            };
        }
        (unsafe {
            cnc_sprintf(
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
pub unsafe fn Set_Scenario_Name_3(this: *mut Self, mut name: *const c_char) {
        if !((name).is_null()) {
            (unsafe {
                let ___dest: *mut c_char = (*this).ScenarioName.as_mut_ptr();
                let ___n: usize = ::std::mem::size_of::<[c_char; 512]>();
                cnc_strncpy(___dest, name, ___n)
            });
            (*this).ScenarioName[((((::std::mem::size_of::<[c_char; 512]>() as usize)
                .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
                as usize)
                .wrapping_sub(1_usize))] = ('\0' as c_char);
            let mut buf: [c_char; 3] = [(0 as c_char); 3];
            {
                let mut __tmp_22 = { (buf.as_mut_ptr() as *mut c_void) };
                let mut __tmp_23 = {
                    ((&mut (*this).ScenarioName[(3) as usize] as *mut c_char)
                        as *const c_void)
                };
                if 2_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_23, __tmp_22, 2_usize)
                }
                __tmp_22
            };
            buf[(2) as usize] = ('\0' as c_char);
            (*this).Scenario = (unsafe { cnc_atoi((buf.as_mut_ptr()).cast_const()) });
        }
    }
}

pub unsafe fn Start_Scenario_149(mut name: *mut c_char, mut briefing: bool) -> bool {
    (unsafe {
        ThemeClass::Stop(&raw mut (*Theme_115_get_mut()))
    });
    (*IsTanyaDead_130_get_mut()) =
        (*SaveTanya_131_get_mut());
    if !(unsafe { Read_Scenario_150(name) }) {
        return (false);
    }
    if (((*Session_116_get_mut()).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        let mut temp: RemapControlType = <RemapControlType>::default();
        {
            let mut __tmp_4 = { ((&mut temp as *mut RemapControlType) as *mut c_void) };
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*ColorRemaps_118_get_mut())
                        [(PlayerColorType_PCOLOR_LTBLUE) as usize]
                        as *mut RemapControlType) as *const c_void),
                    __tmp_4,
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            __tmp_4
        };
        {
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*ColorRemaps_118_get_mut())
                        [(PlayerColorType_PCOLOR_BLUE) as usize]
                        as *mut RemapControlType) as *const c_void),
                    ((&mut (*ColorRemaps_118_get_mut())
                        [(PlayerColorType_PCOLOR_LTBLUE) as usize]
                        as *mut RemapControlType) as *mut c_void),
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            ((&mut (*ColorRemaps_118_get_mut())
                [(PlayerColorType_PCOLOR_LTBLUE) as usize] as *mut RemapControlType)
                as *mut c_void)
        };
        {
            let mut __tmp_5 = { ((&mut temp as *mut RemapControlType) as *const c_void) };
            if ::std::mem::size_of::<RemapControlType>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_5,
                    ((&mut (*ColorRemaps_118_get_mut())
                        [(PlayerColorType_PCOLOR_BLUE) as usize]
                        as *mut RemapControlType) as *mut c_void),
                    ::std::mem::size_of::<RemapControlType>(),
                )
            }
            ((&mut (*ColorRemaps_118_get_mut())
                [(PlayerColorType_PCOLOR_BLUE) as usize] as *mut RemapControlType)
                as *mut c_void)
        };
    }
    (*RequiredCD_129_get_mut()) = -1_i32;
    (unsafe {
        ThemeClass::Stop(&raw mut (*Theme_115_get_mut()))
    });
    if briefing {
        (unsafe { Hide_Mouse_120() });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*VisiblePage_44_get_mut()),
            )
        });
        (unsafe { Show_Mouse_121() });
        (unsafe {
            Play_Movie_123((*Scen_40_get_mut()).IntroMovie)
        });
        (unsafe {
            Play_Movie_123((*Scen_40_get_mut()).BriefMovie)
        });
    }
    if (((*Session_116_get_mut()).Type as i32)
        == (GameType_GAME_NORMAL as i32))
        && (((*Scen_40_get_mut()).BriefMovie as i32)
            == (VQType_VQ_NONE as i32))
    {
        (unsafe { Display_Briefing_Text_GlyphX_144() });
    }
    if briefing {
        (unsafe { Hide_Mouse_120() });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*VisiblePage_44_get_mut()),
            )
        });
        (unsafe { Show_Mouse_121() });
        (unsafe {
            let mut _arg0: VQType =
                (*Scen_40_get_mut()).ActionMovie;
            let _arg1: ThemeType =
                (*Scen_40_get_mut()).TransitTheme;
            Play_Movie_124(_arg0, _arg1)
        });
    }
    if (((*Scen_40_get_mut()).TransitTheme as i32)
        == (ThemeType_THEME_NONE as i32))
    {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*Theme_115_get_mut()),
                ThemeType_THEME_FIRST,
            )
        });
    }
    (unsafe {
        OptionsClass::Set(&raw mut (*Options_114_get_mut()))
    });
    return (true);
}
pub unsafe fn Set_Scenario_Difficulty_151(mut difficulty: i32) {
    if (((*Session_116_get_mut()).Type as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        'switch: {
            match { difficulty } {
                __v if __v == 0 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*(*PlayerPtr_88_get_mut())),
                            DiffType_DIFF_EASY,
                        )
                    });
                    break 'switch;
                }
                __v if __v == 1 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*(*PlayerPtr_88_get_mut())),
                            DiffType_DIFF_NORMAL,
                        )
                    });
                    break 'switch;
                }
                __v if __v == 2 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*(*PlayerPtr_88_get_mut())),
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
pub unsafe fn Read_Scenario_150(mut name: *mut c_char) -> bool {
    (unsafe { Clear_Scenario_152() });
    (*ScenarioInit_132_get_mut()).postfix_inc();
    if (unsafe { Read_Scenario_INI_153(name, false) }) {
        (unsafe { Fill_In_Data_154() });
        (unsafe {
            let mut _arg2: i32 = (*Map_117_get_mut()).MapCellWidth;
            let mut _arg3: i32 =
                (*Map_117_get_mut()).MapCellHeight;
            MapClass::Set_View_Dimensions(
                &raw mut (*Map_117_get_mut()),
                0,
                0,
                _arg2,
                _arg3,
            )
        });
    } else {
        let mut message: [c_char; 200] = [(0 as c_char); 200];
        if !(name).is_null() {
            (unsafe {
                cnc_sprintf(
                    message.as_mut_ptr(),
                    c"Failed to load scenario %s".as_ptr(),
                    Box::new([(name as usize).into()]),
                )
            });
            (unsafe { GlyphX_Debug_Print_63((message.as_mut_ptr()).cast_const()) });
        } else {
            (unsafe { GlyphX_Debug_Print_63(c"Failed to load scenario".as_ptr()) });
        };
        return (false);
    }
    (*ScenarioInit_132_get_mut()).postfix_dec();
    return (true);
}
pub unsafe fn Fill_In_Data_154() {
    (*ScenarioInit_132_get_mut()).postfix_inc();
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index)
        < (unsafe {
            HeapStub_BuildingClass_ptr_::Count(
                &raw mut (*Buildings_91_get_mut()),
            )
        }))
    {
        'for_body: {
            (unsafe {
                BuildingClass::Update_Buildables(
                    &raw mut (*(unsafe {
                        HeapStub_BuildingClass_ptr_::Ptr(
                            &raw mut (*Buildings_91_get_mut()),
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
            &raw mut (*Map_117_get_mut()),
            true,
        )
    });
    (unsafe {
        MapClass::Zone_Reset(
            &raw mut (*Map_117_get_mut()),
            15,
        )
    });
    if !(*Debug_Map_85_get_mut()) {
        (unsafe {
            SidebarClass::Activate(
                (&raw mut (*Map_117_get_mut())) as *mut SidebarClass,
                1,
            )
        });
        (*Scen_40_get_mut()).Views[(0) as usize] = {
            (*Scen_40_get_mut()).Views[(1) as usize] = {
                (*Scen_40_get_mut()).Views[(2) as usize] = {
                    (*Scen_40_get_mut()).Views[(3) as usize] =
                        (*Scen_40_get_mut()).Waypoint
                            [(WaypointEnum_WAYPT_HOME) as usize];
                    (*Scen_40_get_mut()).Views[(3) as usize]
                };
                (*Scen_40_get_mut()).Views[(2) as usize]
            };
            (*Scen_40_get_mut()).Views[(1) as usize]
        };
        (unsafe {
            MapClass::Set_Tactical_Position(
                &raw mut (*Map_117_get_mut()),
                (unsafe {
                    Cell_Coord_39(
                        (((((*Scen_40_get_mut()).Waypoint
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
                &raw mut (*TriggerTypes_97_get_mut()),
            )
        }))
    {
        'for_body: {
            let mut tp: *mut TriggerTypeClass = (unsafe {
                HeapStub_TriggerTypeClass_ptr_::Ptr(
                    &raw mut (*TriggerTypes_97_get_mut()),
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
                        &raw mut (*MapTriggers_99_get_mut()),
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
                        &raw mut (*LogicTriggers_100_get_mut()),
                        (unsafe { Find_Or_Make_102(tp) }),
                    )
                });
            }
            if (((unsafe { TriggerTypeClass::Attaches_To(&raw mut (*tp)) })
                & (AttachType_ATTACH_HOUSE as i32))
                != 0)
            {
                (unsafe {
                    let mut _arg0: *mut TriggerClass = (unsafe { Find_Or_Make_102(tp) });
                    TriggerListStub::Add(
                        &raw mut (*HouseTriggers_101_get_mut())[((*tp).House) as usize],
                        _arg0,
                    )
                });
            }
        }
        index.postfix_inc();
    }
    (*ScenarioInit_132_get_mut()).postfix_dec();
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    x = (((*Map_117_get_mut()).MapCellX) - (1));
    'loop_: while ((x)
        < ((((*Map_117_get_mut()).MapCellX)
            + ((*Map_117_get_mut()).MapCellWidth))
            + (1)))
    {
        'for_body: {
            (*(unsafe {
                let _c: i16 = (unsafe {
                    XY_Cell_38(
                        x,
                        (((*Map_117_get_mut()).MapCellY)
                            - (1)),
                    )
                });
                MapClass::operator_index(
                    &raw mut (*Map_117_get_mut()),
                    _c,
                )
            }))
            .IsVisible = match (
                { true },
                &mut ((*(unsafe {
                    let _c: i16 = (unsafe {
                        XY_Cell_38(
                            x,
                            (((*Map_117_get_mut()).MapCellY)
                                - (1)),
                        )
                    });
                    MapClass::operator_index(
                        &raw mut (*Map_117_get_mut()),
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
                        (((*Map_117_get_mut()).MapCellY)
                            + ((*Map_117_get_mut())
                                .MapCellHeight)),
                    )
                });
                MapClass::operator_index(
                    &raw mut (*Map_117_get_mut()),
                    _c,
                )
            }))
            .IsVisible = match (
                { true },
                &mut ((*(unsafe {
                    let _c: i16 = (unsafe {
                        XY_Cell_38(
                            x,
                            (((*Map_117_get_mut()).MapCellY)
                                + ((*Map_117_get_mut())
                                    .MapCellHeight)),
                        )
                    });
                    MapClass::operator_index(
                        &raw mut (*Map_117_get_mut()),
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
    y = (*Map_117_get_mut()).MapCellY;
    'loop_: while ((y)
        < (((*Map_117_get_mut()).MapCellY)
            + ((*Map_117_get_mut()).MapCellHeight)))
    {
        'for_body: {
            (*(unsafe {
                let _c: i16 = (unsafe {
                    XY_Cell_38(
                        (((*Map_117_get_mut()).MapCellX)
                            - (1)),
                        y,
                    )
                });
                MapClass::operator_index(
                    &raw mut (*Map_117_get_mut()),
                    _c,
                )
            }))
            .IsVisible = match (
                { true },
                &mut ((*(unsafe {
                    let _c: i16 = (unsafe {
                        XY_Cell_38(
                            (((*Map_117_get_mut()).MapCellX)
                                - (1)),
                            y,
                        )
                    });
                    MapClass::operator_index(
                        &raw mut (*Map_117_get_mut()),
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
                        (((*Map_117_get_mut()).MapCellX)
                            + ((*Map_117_get_mut())
                                .MapCellWidth)),
                        y,
                    )
                });
                MapClass::operator_index(
                    &raw mut (*Map_117_get_mut()),
                    _c,
                )
            }))
            .IsVisible = match (
                { true },
                &mut ((*(unsafe {
                    let _c: i16 = (unsafe {
                        XY_Cell_38(
                            (((*Map_117_get_mut()).MapCellX)
                                + ((*Map_117_get_mut())
                                    .MapCellWidth)),
                            y,
                        )
                    });
                    MapClass::operator_index(
                        &raw mut (*Map_117_get_mut()),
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
    if ((*Scen_40_get_mut()).IsToInherit != 0) {
        let mut cptr: *mut CarryoverClass =
            (*Carryover_103_get_mut());
        'loop_: while !((cptr).is_null()) {
            (unsafe { CarryoverClass::Create(&raw mut (*cptr)) });
            cptr = ((unsafe { CarryoverClass::Get_Next(&raw mut (*cptr)) }) as *mut CarryoverClass);
        }
    }
    index = 0;
    'loop_: while ((index)
        < (unsafe {
            HeapStub_TriggerTypeClass_ptr_::Count(
                &raw mut (*TriggerTypes_97_get_mut()),
            )
        }))
    {
        'for_body: {
            let mut tp: *mut TriggerTypeClass = (unsafe {
                HeapStub_TriggerTypeClass_ptr_::Ptr(
                    &raw mut (*TriggerTypes_97_get_mut()),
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
    if ((*Scen_40_get_mut()).IsMoneyTiberium != 0) {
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
    (*Scen_40_get_mut()).BridgeCount = (unsafe {
        MapClass::Intact_Bridge_Count(
            &raw mut (*Map_117_get_mut()),
        )
    });
    (unsafe {
        MapClass::All_To_Look(
            &raw mut (*Map_117_get_mut()),
            (*PlayerPtr_88_get_mut()),
            true,
        )
    });
}
pub unsafe fn Post_Load_Game_155(mut load_multi: i32) {
    (unsafe {
        let mut _arg2: i32 = (*Map_117_get_mut()).MapCellWidth;
        let mut _arg3: i32 = (*Map_117_get_mut()).MapCellHeight;
        MapClass::Set_View_Dimensions(
            &raw mut (*Map_117_get_mut()),
            0,
            0,
            _arg2,
            _arg3,
        )
    });
    if !(load_multi != 0) {
        (unsafe {
            MapClass::Overpass(&raw mut (*Map_117_get_mut()))
        });
    }
    (*Scen_40_get_mut()).BridgeCount = (unsafe {
        MapClass::Intact_Bridge_Count(
            &raw mut (*Map_117_get_mut()),
        )
    });
    (unsafe {
        MapClass::Zone_Reset(
            &raw mut (*Map_117_get_mut()),
            15,
        )
    });
}
pub unsafe fn Clear_Scenario_152() {
    (unsafe {
        CDTimerClass_FrameTimerClass_::operator_assign_3(
            &raw mut (*Scen_40_get_mut()).MissionTimer,
            0,
        )
    });
    (unsafe {
        CDTimerClass_FrameTimerClass_::Stop(
            &raw mut (*Scen_40_get_mut()).MissionTimer,
        )
    });
    (unsafe {
        TTimerClass_FrameTimerClass_::operator_assign_3(
            &raw mut (*Scen_40_get_mut()).Timer,
            0,
        )
    });
    (unsafe {
        CDTimerClass_FrameTimerClass_::operator_assign_3(
            &raw mut (*Scen_40_get_mut()).ShroudTimer,
            0,
        )
    });
    (*Scen_40_get_mut()).IntroMovie = VQType_VQ_NONE;
    (*Scen_40_get_mut()).BriefMovie = VQType_VQ_NONE;
    (*Scen_40_get_mut()).WinMovie = VQType_VQ_NONE;
    (*Scen_40_get_mut()).WinMovie2 = VQType_VQ_NONE;
    (*Scen_40_get_mut()).WinMovie3 = VQType_VQ_NONE;
    (*Scen_40_get_mut()).WinMovie4 = VQType_VQ_NONE;
    (*Scen_40_get_mut()).LoseMovie = VQType_VQ_NONE;
    (*Scen_40_get_mut()).ActionMovie = VQType_VQ_NONE;
    (*Scen_40_get_mut()).IsNoSpyPlane = (false as u32);
    (*Scen_40_get_mut()).IsTanyaEvac = (false as u32);
    (*Scen_40_get_mut()).IsEndOfGame = (false as u32);
    (*Scen_40_get_mut()).IsInheritTimer = (false as u32);
    (*Scen_40_get_mut()).IsToCarryOver = (false as u32);
    (*Scen_40_get_mut()).IsSkipScore = (false as u32);
    (*Scen_40_get_mut()).IsOneTimeOnly = (false as u32);
    (*Scen_40_get_mut()).IsTruckCrate = (false as u32);
    (*Scen_40_get_mut()).IsMoneyTiberium = (false as u32);
    (*Scen_40_get_mut()).IsNoMapSel = (false as u32);
    (*Scen_40_get_mut()).CarryOverCap = 0;
    (unsafe {
        let mut _arg0: fixed = std::mem::zeroed();
        fixed::construct_1(&raw mut _arg0, 0);
        
            (*Scen_40_get_mut()).CarryOverPercent = _arg0
        
    });
    (*Scen_40_get_mut()).TransitTheme = ThemeType_THEME_NONE;
    (*Scen_40_get_mut()).Percent = 0;
    {
        let mut byte_0 = ((*Scen_40_get_mut())
            .GlobalFlags
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[bool; 30]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*Scen_40_get_mut())
            .GlobalFlags
            .as_mut_ptr() as *mut c_void)
    };
    (unsafe {
        TriggerListStub::Clear(
            &raw mut (*MapTriggers_99_get_mut()),
        )
    });
    (unsafe {
        TriggerListStub::Clear(
            &raw mut (*LogicTriggers_100_get_mut()),
        )
    });
    {
        let mut house: HousesType = HousesType_HOUSE_FIRST;
        'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                (unsafe {
                    TriggerListStub::Clear(
                        &raw mut (*HouseTriggers_101_get_mut())[(house) as usize],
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
        MapClass::Init_Clear(&raw mut (*Map_117_get_mut()))
    });
    (unsafe {
        ScoreRec::Init(&raw mut (*Score_80_get_mut()))
    });
    (unsafe {
        LogicRec::Init(&raw mut (*Logic_82_get_mut()))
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
    (unsafe { BaseRec::Init(&raw mut (*Base_81_get_mut())) });
    (unsafe {
        CurrentObjectRec::Clear_All(
            &raw mut (*CurrentObject_83_get_mut()),
        )
    });
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (WaypointEnum_WAYPT_COUNT as i32)) {
            'for_body: {
                (*Scen_40_get_mut()).Waypoint
                    [(index) as usize] = (-1_i32 as i16);
            }
            index.postfix_inc();
        }
    }
}
pub unsafe fn Do_Win_156() {
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*Map_117_get_mut()),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe { Hide_Mouse_120() });
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*Theme_115_get_mut()),
            ThemeType_THEME_QUIET,
        )
    });
    if (((*Session_116_get_mut()).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (*Session_116_get_mut()).GameName[(0) as usize] =
            (0 as c_char);
    }
    let mut x: i32 = (((*Map_117_get_mut()).TacPixelX)
        + ((unsafe {
            Lepton_To_Pixel_134(
                (*Map_117_get_mut()).TacLeptonWidth,
            )
        }) / (2)));
    if (((*Session_116_get_mut()).Type as i32)
        != (GameType_GAME_NORMAL as i32))
        || (!((*Scen_40_get_mut()).IsSkipScore != 0))
    {
        (unsafe {
            Set_Logic_Page_137(&mut (*SeenBuff_47_get_mut()))
        });
        (unsafe {
            MapClass::Flag_To_Redraw(
                &raw mut (*Map_117_get_mut()),
                true,
            )
        });
        (unsafe {
            MapClass::Render(&raw mut (*Map_117_get_mut()))
        });
        (unsafe {
            Fancy_Text_Print_104(
                1004,
                x,
                ((90) * (1)),
                (&mut (*ColorRemaps_118_get_mut())
                    [(PlayerColorType_PCOLOR_RED) as usize]
                    as *mut RemapControlType),
                0,
                ((((1) | (8)) | (32)) | (4)),
            )
        });
        (*CountDownTimer_58_get_mut()) = ((60) * (3));
        'loop_: while (unsafe { Is_Speaking_76() }) {}
        (unsafe { Speak_77(VoxType_VOX_ACCOMPLISHED) });
        'loop__2: while ((*CountDownTimer_58_get_mut()) != 0)
            || (unsafe { Is_Speaking_76() })
        {
            (unsafe { Call_Back_50() });
        }
    }
    if (((*Session_116_get_mut()).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        if !((*Session_116_get_mut()).Play) {
            (*Session_116_get_mut())
                .GamesPlayed
                .postfix_inc();
            (unsafe { Multi_Score_Presentation_135() });
            (*Session_116_get_mut())
                .CurGame
                .postfix_inc();
            if (((*Session_116_get_mut()).CurGame) >= (16)) {
                (*Session_116_get_mut()).CurGame =
                    ((16) - (1));
            }
        }
        (*GameActive_55_get_mut()) = 0;
        (unsafe { Show_Mouse_121() });
        return;
    }
    (unsafe { Hide_Mouse_120() });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*VisiblePage_44_get_mut()),
        )
    });
    (unsafe { Show_Mouse_121() });
    (unsafe { Play_Movie_123((*Scen_40_get_mut()).WinMovie) });
    (unsafe {
        Play_Movie_123((*Scen_40_get_mut()).WinMovie2)
    });
    (unsafe {
        Play_Movie_123((*Scen_40_get_mut()).WinMovie3)
    });
    (unsafe {
        Play_Movie_123((*Scen_40_get_mut()).WinMovie4)
    });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_49_get_mut())),
        )
    });
    (*SaveTanya_131_get_mut()) =
        (*IsTanyaDead_130_get_mut());
    (*Scen_40_get_mut()).CarryOverTimer = (unsafe {
        CDTimerClass_FrameTimerClass_::to_i32(
            &raw const (*Scen_40_get_mut()).MissionTimer,
        )
    });
    if !((*Session_116_get_mut()).Play) {
        (unsafe {
            KeyboardClass::Clear(
                &raw mut (*(*Keyboard_49_get_mut())),
            )
        });
        if !((*Scen_40_get_mut()).IsSkipScore != 0) {
            (unsafe {
                ScoreRec::Presentation(
                    &raw mut (*Score_80_get_mut()),
                )
            });
        }
        if ((*Scen_40_get_mut()).IsOneTimeOnly != 0) {
            (*GameActive_55_get_mut()) = (false as i32);
            (unsafe { Show_Mouse_121() });
            return;
        }
        if ((*Scen_40_get_mut()).IsNoMapSel != 0) {
            (*Scen_40_get_mut()).ScenarioName[(6) as usize] =
                ('B' as c_char);
        } else {
            (unsafe {
                ScenarioClass::Set_Scenario_Name_3(
                    &raw mut (*Scen_40_get_mut()),
                    (unsafe { Map_Selection_71() }),
                )
            });
        }
        (unsafe {
            KeyboardClass::Clear(
                &raw mut (*(*Keyboard_49_get_mut())),
            )
        });
    }
    (*Scen_40_get_mut()).CarryOverMoney =
        (*(*PlayerPtr_88_get_mut())).Credits;
    if ((*Scen_40_get_mut()).IsToCarryOver != 0) {
        'loop_: while !(*Carryover_103_get_mut()).is_null() {
            let mut cptr: *mut CarryoverClass = ((unsafe {
                CarryoverClass::Get_Next(
                    &raw mut (*(*Carryover_103_get_mut())),
                )
            }) as *mut CarryoverClass);
            (unsafe {
                CarryoverClass::Remove(
                    &raw mut (*(*Carryover_103_get_mut())),
                )
            });
            {
                let mut __p = (*Carryover_103_get_mut());
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*Carryover_103_get_mut()) = cptr;
        }
        {
            let mut building_index: i32 = 0;
            'loop_: while ((building_index)
                < (unsafe {
                    HeapStub_BuildingClass_ptr_::Count(
                        &raw mut (*Buildings_91_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        HeapStub_BuildingClass_ptr_::Ptr(
                            &raw mut (*Buildings_91_get_mut()),
                            building_index,
                        )
                    });
                    if ((!(building).is_null()) && (!((*building).IsInLimbo)))
                        && (((*building).Strength) > (0))
                    {
                        let mut cptr: *mut CarryoverClass = {
                            let mut __p: *mut CarryoverClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            CarryoverClass::construct_1(__p, building);
                            __p
                        };
                        if !(cptr).is_null() {
                            if !(*Carryover_103_get_mut())
                                .is_null()
                            {
                                (unsafe {
                                    CarryoverClass::Add_Tail(
                                        &raw mut (*cptr),
                                        &mut (*(*Carryover_103_get_mut())),
                                    )
                                });
                            } else {
                                (*Carryover_103_get_mut()) =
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
                        &raw mut (*Units_92_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (unsafe {
                        HeapStub_UnitClass_ptr_::Ptr(
                            &raw mut (*Units_92_get_mut()),
                            unit_index,
                        )
                    });
                    if ((!(unit).is_null()) && (!((*unit).IsInLimbo))) && (((*unit).Strength) > (0))
                    {
                        let mut cptr: *mut CarryoverClass = {
                            let mut __p: *mut CarryoverClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            CarryoverClass::construct_2(__p, unit);
                            __p
                        };
                        if !(cptr).is_null() {
                            if !(*Carryover_103_get_mut())
                                .is_null()
                            {
                                (unsafe {
                                    CarryoverClass::Add_Tail(
                                        &raw mut (*cptr),
                                        &mut (*(*Carryover_103_get_mut())),
                                    )
                                });
                            } else {
                                (*Carryover_103_get_mut()) =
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
                        &raw mut (*Infantry_93_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut infantry: *mut InfantryClass = (unsafe {
                        HeapStub_InfantryClass_ptr_::Ptr(
                            &raw mut (*Infantry_93_get_mut()),
                            infantry_index,
                        )
                    });
                    if ((!(infantry).is_null()) && (!((*infantry).IsInLimbo)))
                        && (((*infantry).Strength) > (0))
                    {
                        let mut cptr: *mut CarryoverClass = {
                            let mut __p: *mut CarryoverClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            CarryoverClass::construct_3(__p, infantry);
                            __p
                        };
                        if !(cptr).is_null() {
                            if !(*Carryover_103_get_mut())
                                .is_null()
                            {
                                (unsafe {
                                    CarryoverClass::Add_Tail(
                                        &raw mut (*cptr),
                                        &mut (*(*Carryover_103_get_mut())),
                                    )
                                });
                            } else {
                                (*Carryover_103_get_mut()) =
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
                        &raw mut (*Vessels_94_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut vessel: *mut VesselClass = (unsafe {
                        HeapStub_VesselClass_ptr_::Ptr(
                            &raw mut (*Vessels_94_get_mut()),
                            vessel_index,
                        )
                    });
                    if ((!(vessel).is_null()) && (!((*vessel).IsInLimbo)))
                        && (((*vessel).Strength) > (0))
                    {
                        let mut cptr: *mut CarryoverClass = {
                            let mut __p: *mut CarryoverClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            CarryoverClass::construct_4(__p, vessel);
                            __p
                        };
                        if !(cptr).is_null() {
                            if !(*Carryover_103_get_mut())
                                .is_null()
                            {
                                (unsafe {
                                    CarryoverClass::Add_Tail(
                                        &raw mut (*cptr),
                                        &mut (*(*Carryover_103_get_mut())),
                                    )
                                });
                            } else {
                                (*Carryover_103_get_mut()) =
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
            (*Scen_40_get_mut())
                .ScenarioName
                .as_mut_ptr(),
            true,
        )
    });
    if ((*Scen_40_get_mut()).IsInheritTimer != 0) {
        (unsafe {
            let _v: i32 = (*Scen_40_get_mut()).CarryOverTimer;
            CDTimerClass_FrameTimerClass_::operator_assign_3(
                &raw mut (*Scen_40_get_mut()).MissionTimer,
                _v,
            )
        });
        (unsafe {
            CDTimerClass_FrameTimerClass_::Start(
                &raw mut (*Scen_40_get_mut()).MissionTimer,
            )
        });
    }
    (unsafe {
        MapClass::Render(&raw mut (*Map_117_get_mut()))
    });
    (unsafe {
        PaletteClass::Set_2(
            &raw mut (*GamePalette_113_get_mut()),
            ((60) / (8)),
            Some(Call_Back_50),
        )
    });
    (unsafe { Show_Mouse_121() });
}
pub unsafe fn Do_Lose_157() {
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*Map_117_get_mut()),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe { Hide_Mouse_120() });
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*Theme_115_get_mut()),
            ThemeType_THEME_QUIET,
        )
    });
    if (((*Session_116_get_mut()).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (*Session_116_get_mut()).GameName[(0) as usize] =
            (0 as c_char);
    }
    let mut x: i32 = (((*Map_117_get_mut()).TacPixelX)
        + ((unsafe {
            Lepton_To_Pixel_134(
                (*Map_117_get_mut()).TacLeptonWidth,
            )
        }) / (2)));
    (unsafe {
        Set_Logic_Page_137(&mut (*SeenBuff_47_get_mut()))
    });
    (unsafe {
        Fancy_Text_Print_104(
            1005,
            x,
            ((90) * (1)),
            (&mut (*ColorRemaps_118_get_mut())
                [(PlayerColorType_PCOLOR_RED) as usize] as *mut RemapControlType),
            0,
            ((((1) | (8)) | (32)) | (4)),
        )
    });
    (*CountDownTimer_58_get_mut()) = ((60) * (3));
    'loop_: while (unsafe { Is_Speaking_76() }) {}
    (unsafe { Speak_77(VoxType_VOX_FAIL) });
    'loop__3: while ((*CountDownTimer_58_get_mut()) != 0)
        || (unsafe { Is_Speaking_76() })
    {
        (unsafe { Call_Back_50() });
    }
    if (((*Session_116_get_mut()).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        if !((*Session_116_get_mut()).Play) {
            (*Session_116_get_mut())
                .GamesPlayed
                .postfix_inc();
            (unsafe { Multi_Score_Presentation_135() });
            (*Session_116_get_mut())
                .CurGame
                .postfix_inc();
            if (((*Session_116_get_mut()).CurGame) >= (16)) {
                (*Session_116_get_mut()).CurGame =
                    ((16) - (1));
            }
        }
        (*GameActive_55_get_mut()) = 0;
        (unsafe { Show_Mouse_121() });
        return;
    }
    (unsafe { Hide_Mouse_120() });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*VisiblePage_44_get_mut()),
        )
    });
    (unsafe { Show_Mouse_121() });
    (unsafe {
        Play_Movie_123((*Scen_40_get_mut()).LoseMovie)
    });
    (unsafe {
        PaletteClass::Set_1(
            &raw mut (*GamePalette_113_get_mut()),
        )
    });
    (unsafe { Show_Mouse_121() });
    if (!((*Session_116_get_mut()).Play))
        && (!(unsafe { WWMessageBox::Process_1(&mut <WWMessageBox>::default(), 1007, 1001, 1002) }))
    {
        (unsafe { Hide_Mouse_120() });
        (unsafe {
            KeyboardClass::Clear(
                &raw mut (*(*Keyboard_49_get_mut())),
            )
        });
        (unsafe {
            Start_Scenario_149(
                (*Scen_40_get_mut())
                    .ScenarioName
                    .as_mut_ptr(),
                false,
            )
        });
        if ((*Scen_40_get_mut()).IsInheritTimer != 0) {
            (unsafe {
                let _v: i32 =
                    (*Scen_40_get_mut()).CarryOverTimer;
                CDTimerClass_FrameTimerClass_::operator_assign_3(
                    &raw mut (*Scen_40_get_mut()).MissionTimer,
                    _v,
                )
            });
            (unsafe {
                CDTimerClass_FrameTimerClass_::Start(
                    &raw mut (*Scen_40_get_mut()).MissionTimer,
                )
            });
        }
        (unsafe {
            MapClass::Render(&raw mut (*Map_117_get_mut()))
        });
    } else {
        (unsafe { Hide_Mouse_120() });
        (*GameActive_55_get_mut()) = 0;
    }
    (unsafe {
        PaletteClass::Set_2(
            &raw mut (*GamePalette_113_get_mut()),
            ((60) / (8)),
            Some(Call_Back_50),
        )
    });
    (unsafe { Show_Mouse_121() });
}
pub unsafe fn Do_Restart_158() {
    let mut timer: CDTimerClass_SystemTimerClass_ = std::mem::zeroed();
    (unsafe { CDTimerClass_SystemTimerClass_::operator_assign_3(&raw mut timer, ((15) * (4))) });
    (unsafe {
        ThemeClass::Queue_Song(
            &raw mut (*Theme_115_get_mut()),
            ThemeType_THEME_QUIET,
        )
    });
    (unsafe { WWMessageBox::Process_2(&mut <WWMessageBox>::default(), 1006, -1_i32) });
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*Map_117_get_mut()),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_49_get_mut())),
        )
    });
    (unsafe {
        Start_Scenario_149(
            (*Scen_40_get_mut())
                .ScenarioName
                .as_mut_ptr(),
            false,
        )
    });
    if ((*Scen_40_get_mut()).IsInheritTimer != 0) {
        (unsafe {
            let _v: i32 = (*Scen_40_get_mut()).CarryOverTimer;
            CDTimerClass_FrameTimerClass_::operator_assign_3(
                &raw mut (*Scen_40_get_mut()).MissionTimer,
                _v,
            )
        });
        (unsafe {
            CDTimerClass_FrameTimerClass_::Start(
                &raw mut (*Scen_40_get_mut()).MissionTimer,
            )
        });
    }
    'loop_: while ((unsafe { CDTimerClass_SystemTimerClass_::to_i32(&raw const timer) }) > (0)) {
        (unsafe { Call_Back_50() });
    }
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_49_get_mut())),
        )
    });
    (unsafe {
        MapClass::Render(&raw mut (*Map_117_get_mut()))
    });
}
pub unsafe fn Restate_Mission_159(
    mut name: *const c_char,
    mut button1: i32,
    mut button2: i32,
) -> bool {
    if !(name).is_null() {
        let mut brief: bool = true;
        let mut buffer: [c_char; 25] = [(0 as c_char); 25];
        if (((*Scen_40_get_mut()).BriefMovie as i32)
            != (VQType_VQ_NONE as i32))
        {
            (unsafe {
                cnc_sprintf(
                    buffer.as_mut_ptr(),
                    c"%s.VQA".as_ptr(),
                    Box::new(
                        [(((*VQName_60_get_mut())[((*Scen_40_get_mut()).BriefMovie) as usize] as usize).into())],
                    ),
                )
            });
        }
        if (((*Scen_40_get_mut()).BriefMovie as i32)
            == (VQType_VQ_NONE as i32))
            || (!({
                let mut __tmp_14: CCFileClass = std::mem::zeroed();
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
        if (cnc_strlen(
            ((*Scen_40_get_mut())
                .BriefingText
                .as_mut_ptr())
            .cast_const(),
        ) != 0)
        {
            (unsafe {
                cnc_strcpy(
                    (*_ShapeBuffer_139_get_mut()).as_mut_ptr(),
                    ((*Scen_40_get_mut())
                        .BriefingText
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (unsafe {
                GraphicBufferClass::Set_9(
                    &raw mut (*BlackPalette_48_get_mut()),
                    ((60) / (4)),
                    Some(Call_Back_50),
                )
            });
            if ((unsafe {
                BGMessageBox_160(
                    ((*_ShapeBuffer_139_get_mut())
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
pub unsafe fn BGMessageBox_160(mut msg: *const c_char, mut btn1: i32, mut btn2: i32) -> i32 {
    let mut buffer: [c_char; 511] = [(0 as c_char); 511];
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
    let mut b1txt: *const c_char = (unsafe { Text_String_146(btn1) }).cast_const();
    let mut b2txt: *const c_char = (unsafe { Text_String_146(btn2) }).cast_const();
    let mut b3txt: *const c_char = c"MORE".as_ptr();
    let mut briefsnd: *const c_void = (unsafe { MFCD::Retrieve(c"BRIEFING.AUD".as_ptr()) });
    (unsafe {
        GadgetClass::Set_Color_Scheme(
            (&mut (*ColorRemaps_118_get_mut())
                [(PlayerColorType_PCOLOR_TYPE) as usize] as *mut RemapControlType),
        )
    });
    if ((cnc_strlen(msg)) <= (((511) - (1)) as usize)) {
        b3txt = c"".as_ptr();
    }
    let mut seen_buff_save: GraphicBufferClass = std::mem::zeroed();
    GraphicBufferClass::construct_1(&raw mut seen_buff_save, 
            (unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*VisiblePage_44_get_mut()),
                )
            }),
            (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*VisiblePage_44_get_mut()),
                )
            }),
            std::ptr::null_mut()
        );
    if (((*b1txt) as i32) == (('\0' as c_char) as i32)) {
        b1txt = b2txt;
        b2txt = c"".as_ptr();
        if (((*b1txt) as i32) == (('\0' as c_char) as i32)) {
            b1txt = std::ptr::null();
        }
    }
    if (((*b2txt) as i32) == (('\0' as c_char) as i32)) {
        b2txt = std::ptr::null();
        if (((*b3txt) as i32) != (('\0' as c_char) as i32)) {
            b2txt = b3txt;
            b3txt = c"".as_ptr();
            morebutton = 1;
        }
    }
    if (((*b3txt) as i32) == (('\0' as c_char) as i32)) {
        b3txt = std::ptr::null();
    }
    (unsafe {
        Fancy_Text_Print_104(
            -1_i32,
            0,
            0,
            (&mut (*ColorRemaps_118_get_mut())
                [(PlayerColorType_PCOLOR_TYPE) as usize] as *mut RemapControlType),
            0,
            ((16) | (32)),
        )
    });
    let mut b1char: c_char = (0 as c_char);
    let mut b2char: c_char = (0 as c_char);
    let mut b3char: c_char = (0 as c_char);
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
        }) as c_char);
        bheight = (((*FontHeight_56_get_mut())
            + (*FontYSpacing_57_get_mut()))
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
            }) as c_char);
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
                }) as c_char);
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
    buffer[((511) - (1)) as usize] = (0 as c_char);
    let mut buffend: i32 = ((511) - (1));
    (unsafe { cnc_strncpy(buffer.as_mut_ptr(), msg, (((511) - (1)) as usize)) });
    if ((cnc_strlen((buffer.as_mut_ptr()).cast_const())) != (cnc_strlen(msg))) {
        'loop_: while ((buffer[(buffend) as usize] as i32) != ((' ' as c_char) as i32)) {
            buffend.postfix_dec();
        }
        buffer[(buffend) as usize] = (0 as c_char);
    }
    (unsafe {
        Fancy_Text_Print_104(
            -1_i32,
            0,
            0,
            (&mut (*ColorRemaps_118_get_mut())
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
            &raw mut (*SeenBuff_47_get_mut()),
        )
    }) - (width))
        / (2));
    let mut y: i32 = (((unsafe {
        GraphicBufferClass::Get_Height(
            &raw mut (*SeenBuff_47_get_mut()),
        )
    }) - (height))
        / (2));
    (unsafe {
        Set_Logic_Page_137(&mut (*SeenBuff_47_get_mut()))
    });
    let mut button1: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut button1, 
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
        );
    let mut button2: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut button2, 
            2,
            b2txt,
            2,
            (((x) + (width)) - ((bwidth) + (10))),
            (((y) + (height)) - ((bheight) + (5))),
            bwidth
        );
    let mut button3: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut button3, 3, b3txt, 2, 0, (((y) + (height)) - ((bheight) + (5))));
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
    let mut filename: *mut c_char = (c"SOVPAPER.PCX".as_ptr()).cast_mut();
    if (((*(*(*PlayerPtr_88_get_mut())).Class).House as i32)
        != (HousesType_HOUSE_USSR as i32))
        && (((*(*(*PlayerPtr_88_get_mut())).Class).House
            as i32)
            != (HousesType_HOUSE_UKRAINE as i32))
    {
        filename = (c"ALIPAPER.PCX".as_ptr()).cast_mut();
    }
    (unsafe {
        Load_Title_Screen_73(
            (filename).cast_const(),
            (&raw mut (*HidPage_45_get_mut())
                as *mut GraphicBufferClass),
            (unsafe { PaletteClass::Get_Data(&raw mut temp) }),
        )
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*HidPage_45_get_mut()),
            &mut (*SeenPage_46_get_mut()),
        )
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*VisiblePage_44_get_mut()),
            &mut seen_buff_save,
        )
    });
    (unsafe {
        Set_Font_Palette_70(
            (*_scorepal_161_get_mut()).as_mut_ptr(),
        )
    });
    (unsafe { PaletteClass::Set_2(&raw mut temp, ((60) / (4)), Some(Call_Back_50)) });
    let mut bufindex: i32 = 0;
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_49_get_mut())),
        )
    });
    (unsafe {
        Set_Font_Palette_70(
            (*_scorepal_161_get_mut()).as_mut_ptr(),
        )
    });
    let mut xprint: i32 = ((x) + (20));
    let mut yprint: i32 = ((y) + (25));
    let mut __do_while = true;
    'loop_: while __do_while || (buffer[((bufindex.prefix_inc_deref())) as usize] != 0) {
        __do_while = false;
        if (*AllSurfaces_79_get_mut()).SurfacesRestored {
            (*AllSurfaces_79_get_mut()).SurfacesRestored =
                false;
            (unsafe { Hide_Mouse_120() });
            (unsafe {
                GraphicBufferClass::Blit(
                    &raw mut seen_buff_save,
                    &mut (*VisiblePage_44_get_mut()),
                )
            });
            display = (true as i32);
            (unsafe { Show_Mouse_121() });
        }
        let mut bufprint: [c_char; 2] = [(0 as c_char); 2];
        bufprint[(1) as usize] = (0 as c_char);
        bufprint[(0) as usize] = buffer[(bufindex) as usize];
        if ((bufprint[(0) as usize] as i32) == (('\r' as c_char) as i32))
            || ((bufprint[(0) as usize] as i32) == (('@' as c_char) as i32))
        {
            xprint = ((x) + (20));
            yprint += ((*FontHeight_56_get_mut())
                + (*FontYSpacing_57_get_mut()));
        } else {
            if ((bufprint[(0) as usize] as i32) != (20)) {
                (unsafe {
                    GraphicBufferClass::Print_10(
                        &raw mut (*SeenPage_46_get_mut()),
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
        if ((bufprint[(0) as usize] as i32) == (('\r' as c_char) as i32))
            || ((bufprint[(0) as usize] as i32) == (('@' as c_char) as i32))
        {
            (unsafe {
                Play_Sample_138(
                    briefsnd,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Volume_7(
                            &raw mut (*Options_114_get_mut()),
                            135,
                        )
                    }),
                )
            });
            let mut cd: CDTimerClass_SystemTimerClass_ = std::mem::zeroed();
            (unsafe { CDTimerClass_SystemTimerClass_::operator_assign_3(&raw mut cd, 5) });
            let mut __do_while = true;
            'loop__4: while __do_while
                || ((!(unsafe {
                    KeyboardClass::Check(
                        &raw mut (*(*Keyboard_49_get_mut())),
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
            &raw mut (*(*Keyboard_49_get_mut())),
        )
    });
    if !(buttonlist).is_null() {
        process = true;
        pressed = false;
        'loop_: while process {
            if (*AllSurfaces_79_get_mut()).SurfacesRestored {
                (*AllSurfaces_79_get_mut()).SurfacesRestored =
                    false;
                (unsafe { Hide_Mouse_120() });
                (unsafe {
                    GraphicBufferClass::Blit(
                        &raw mut seen_buff_save,
                        &mut (*VisiblePage_44_get_mut()),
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
                                            &raw mut (*(*Keyboard_49_get_mut())),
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
                                                &raw mut (*(*Keyboard_49_get_mut())),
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
                                                &raw mut (*(*Keyboard_49_get_mut())),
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
                &raw mut (*(*Keyboard_49_get_mut())),
            )
        });
    }
    if ((retval) == ((morebutton) - (1))) && ((cnc_strlen(msg)) > (((511) - (1)) as usize)) {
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
                        &raw mut (*BlackPalette_48_get_mut()),
                        ((60) / (4)),
                        Some(Call_Back_50),
                    )
                });
                (unsafe {
                    GraphicBufferClass::Clear(
                        &raw mut (*SeenPage_46_get_mut()),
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
            (&mut (*ColorRemaps_118_get_mut())
                [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                as *mut RemapControlType),
        )
    });
    return (retval);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _scorepal_161_SyncCell<T>(T);
impl<T> std::ops::Deref for _scorepal_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _scorepal_161_SyncCell<T> {}
unsafe impl<T> Send for _scorepal_161_SyncCell<T> {}

unsafe fn __static_init__scorepal_161() -> _scorepal_161_SyncCell<[u8; 16]> {
    _scorepal_161_SyncCell(unsafe { 
    [
        0_u8, 1_u8, 12_u8, 13_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 255_u8, 252_u8,
        253_u8, 14_u8, 248_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _scorepal_161: std::sync::OnceLock<_scorepal_161_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _scorepal_161_get() -> &'static [u8; 16] {
    &_scorepal_161.get_or_init(|| unsafe { __static_init__scorepal_161() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _scorepal_161_get_mut() -> &'static mut [u8; 16] {
    let cell = _scorepal_161.get_or_init(|| unsafe { __static_init__scorepal_161() });
    &mut (*(cell as *const _scorepal_161_SyncCell<[u8; 16]> as *mut _scorepal_161_SyncCell<[u8; 16]>)).0
}

pub unsafe fn Read_Scenario_INI_153(mut fname: *mut c_char, mut _a1: bool) -> bool {
    (*ScenarioInit_132_get_mut()).postfix_inc();
    (unsafe { Clear_Scenario_152() });
    if (((*Session_116_get_mut()).Type as i32)
        == (GameType_GAME_NORMAL as i32))
        || ((*Session_116_get_mut()).ScenarioIsOfficial)
    {
        if (((*Scen_40_get_mut()).Scenario) == (1))
            && (((*Scen_40_get_mut()).ScenarioName
                [(2) as usize] as i32)
                != (('A' as c_char) as i32))
        {
            (*RequiredCD_129_get_mut()) = -1_i32;
        } else {
            if (((*Session_116_get_mut()).Type as i32)
                != (GameType_GAME_NORMAL as i32))
            {
                if (((*Scen_40_get_mut()).Scenario) > (24)) {
                    (*RequiredCD_129_get_mut()) = 2;
                } else {
                    (*RequiredCD_129_get_mut()) = -1_i32;
                }
            } else {
                if (((*Scen_40_get_mut()).Scenario) >= (20))
                    || (((*Scen_40_get_mut()).ScenarioName
                        [(2) as usize] as i32)
                        == (('A' as c_char) as i32))
                {
                    (*RequiredCD_129_get_mut()) = 2;
                } else {
                    if (((*Scen_40_get_mut()).ScenarioName
                        [(2) as usize] as i32)
                        == (('U' as c_char) as i32))
                    {
                        (*RequiredCD_129_get_mut()) = 1;
                    } else {
                        if (((*Scen_40_get_mut()).ScenarioName
                            [(2) as usize] as i32)
                            == (('G' as c_char) as i32))
                        {
                            (*RequiredCD_129_get_mut()) = 0;
                        }
                    }
                }
            }
        }
        if !(unsafe {
            Force_CD_Available_52((*RequiredCD_129_get_mut()))
        }) {
            (unsafe {
                Prog_End_51(
                    c"Read_Scenario_INI Force_CD_Available failed".as_ptr(),
                    true,
                )
            });
            if !(*RunningAsDLL_54_get_mut()) {
                (unsafe { Emergency_Exit_53(1) });
            }
        }
    } else {
        (*RequiredCD_129_get_mut()) = -1_i32;
    }
    let mut ini: CCINIClass = <CCINIClass>::default();
    let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, (fname).cast_const());
    let mut result: i32 = ((unsafe { CCINIClass::Load_3(&raw mut ini, &file, true) }) as i32);
    if ((result) == (0)) {
        (unsafe { GlyphX_Debug_Print_63(c"Failed to load scenario file".as_ptr()) });
        (unsafe { GlyphX_Debug_Print_63((fname).cast_const()) });
        return (false);
    }
    (unsafe { GlyphX_Debug_Print_63(c"Loaded scenario file".as_ptr()) });
    (unsafe { GlyphX_Debug_Print_64(&mut file) });
    if ((result) == (2)) {
        if (((*Scen_40_get_mut()).ScenarioName[(2) as usize]
            as i32)
            != (('M' as c_char) as i32))
            || (((*Scen_40_get_mut()).Scenario) >= (25))
        {
            (unsafe { GlyphX_Debug_Print_63(c"Scenario digest is wrong".as_ptr()) });
        }
    }
    (unsafe {
        RulesClass::General_2(
            &raw mut (*Rule_43_get_mut()),
            &mut (*RuleINI_42_get_mut()),
        )
    });
    (unsafe {
        RulesClass::Recharge_3(
            &raw mut (*Rule_43_get_mut()),
            &mut (*RuleINI_42_get_mut()),
        )
    });
    (unsafe {
        RulesClass::AI_4(
            &raw mut (*Rule_43_get_mut()),
            &mut (*RuleINI_42_get_mut()),
        )
    });
    (unsafe {
        RulesClass::Powerups_5(
            &raw mut (*Rule_43_get_mut()),
            &mut (*RuleINI_42_get_mut()),
        )
    });
    (unsafe {
        RulesClass::Land_Types_6(
            &raw mut (*Rule_43_get_mut()),
            &mut (*RuleINI_42_get_mut()),
        )
    });
    (unsafe {
        RulesClass::Themes_7(
            &raw mut (*Rule_43_get_mut()),
            &mut (*RuleINI_42_get_mut()),
        )
    });
    (unsafe {
        RulesClass::IQ_8(
            &raw mut (*Rule_43_get_mut()),
            &mut (*RuleINI_42_get_mut()),
        )
    });
    (unsafe {
        RulesClass::Objects_9(
            &raw mut (*Rule_43_get_mut()),
            &mut (*RuleINI_42_get_mut()),
        )
    });
    (unsafe {
        RulesClass::Difficulty_10(
            &raw mut (*Rule_43_get_mut()),
            &mut (*RuleINI_42_get_mut()),
        )
    });
    {
        let mut iindex: i32 = 0;
        'loop_: while ((iindex)
            < (unsafe {
                HeapStub_InfantryTypeClass_ptr_::Count(
                    &raw mut (*InfantryTypes_98_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut itype: *mut InfantryTypeClass = (unsafe {
                    HeapStub_InfantryTypeClass_ptr_::Ptr(
                        &raw mut (*InfantryTypes_98_get_mut()),
                        iindex,
                    )
                });
                if (*itype).IsCivilian {
                    (*itype).GraphicName[(0) as usize] = ('\0' as c_char);
                }
            }
            iindex.postfix_inc();
        }
    }
    (unsafe {
        RulesClass::General_2(
            &raw mut (*Rule_43_get_mut()),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Recharge_3(
            &raw mut (*Rule_43_get_mut()),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::AI_4(
            &raw mut (*Rule_43_get_mut()),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Powerups_5(
            &raw mut (*Rule_43_get_mut()),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Land_Types_6(
            &raw mut (*Rule_43_get_mut()),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Themes_7(
            &raw mut (*Rule_43_get_mut()),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::IQ_8(
            &raw mut (*Rule_43_get_mut()),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Objects_9(
            &raw mut (*Rule_43_get_mut()),
            &mut ini,
        )
    });
    (unsafe {
        RulesClass::Difficulty_10(
            &raw mut (*Rule_43_get_mut()),
            &mut ini,
        )
    });
    if (((*Session_116_get_mut()).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            fixed::construct_5(&raw mut _arg0, 9, 10);
            
                (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_ENGLAND,) })).ArmorBias =
                    _arg0
            
        });
        (unsafe {
            let mut _arg0: fixed = std::mem::zeroed();
            fixed::construct_5(&raw mut _arg0, 9, 10);
            
                (*(unsafe { HouseTypeClass::As_Reference(HousesType_HOUSE_FRANCE,) })).ROFBias =
                    _arg0
            
        });
        (*Rule_43_get_mut()).IsTGrowth =
            (*Special_84_get_mut()).IsTGrowth;
        (*Rule_43_get_mut()).IsTSpread =
            (*Special_84_get_mut()).IsTSpread;
    }
    (*ScenarioCRC_59_get_mut()) = 0;
    let BASIC: *const c_char = c"Basic".as_ptr();
    (unsafe {
        let _b: *mut c_char = (*Scen_40_get_mut())
            .Description
            .as_mut_ptr();
        let _n: i32 = (::std::mem::size_of::<[c_char; 44]>() as i32);
        INIClass::Get_String(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"Name".as_ptr(),
            c"<none>".as_ptr(),
            _b,
            _n,
        )
    });
    (*Scen_40_get_mut()).IntroMovie = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Intro".as_ptr(),
            (*Scen_40_get_mut()).IntroMovie,
        )
    });
    (*Scen_40_get_mut()).BriefMovie = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Brief".as_ptr(),
            (*Scen_40_get_mut()).BriefMovie,
        )
    });
    (*Scen_40_get_mut()).WinMovie = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Win".as_ptr(),
            (*Scen_40_get_mut()).WinMovie,
        )
    });
    (*Scen_40_get_mut()).WinMovie2 = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Win2".as_ptr(),
            (*Scen_40_get_mut()).WinMovie2,
        )
    });
    (*Scen_40_get_mut()).WinMovie3 = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Win3".as_ptr(),
            (*Scen_40_get_mut()).WinMovie3,
        )
    });
    (*Scen_40_get_mut()).WinMovie4 = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Win4".as_ptr(),
            (*Scen_40_get_mut()).WinMovie4,
        )
    });
    (*Scen_40_get_mut()).LoseMovie = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Lose".as_ptr(),
            (*Scen_40_get_mut()).LoseMovie,
        )
    });
    (*Scen_40_get_mut()).ActionMovie = (unsafe {
        CCINIClass::Get_VQType(
            &raw mut ini,
            BASIC,
            c"Action".as_ptr(),
            (*Scen_40_get_mut()).ActionMovie,
        )
    });
    (*Scen_40_get_mut()).IsToCarryOver = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"ToCarryOver".as_ptr(),
            ((*Scen_40_get_mut()).IsToCarryOver != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).IsToInherit = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"ToInherit".as_ptr(),
            ((*Scen_40_get_mut()).IsToInherit != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).IsInheritTimer = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"TimerInherit".as_ptr(),
            ((*Scen_40_get_mut()).IsInheritTimer != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).IsEndOfGame = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"EndOfGame".as_ptr(),
            ((*Scen_40_get_mut()).IsEndOfGame != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).IsTanyaEvac = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"CivEvac".as_ptr(),
            ((*Scen_40_get_mut()).IsTanyaEvac != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).TransitTheme = (unsafe {
        CCINIClass::Get_ThemeType(&raw mut ini, BASIC, c"Theme".as_ptr(), ThemeType_THEME_NONE)
    });
    (*NewINIFormat_74_get_mut()) =
        (unsafe { INIClass::Get_Int((&raw mut ini) as *mut INIClass, BASIC, c"NewINIFormat".as_ptr(), 0) });
    (unsafe {
        let mut _arg0: fixed = std::mem::zeroed();
        (unsafe {
            let mut _d: fixed = std::mem::zeroed();
            std::ptr::write(&raw mut _d, (*Scen_40_get_mut()).CarryOverPercent);;
            INIClass::Get_Fixed(
                (&raw mut ini) as *mut INIClass,
                &raw mut _arg0,
                BASIC,
                c"CarryOverMoney".as_ptr(),
                &mut _d,
            )
        });
        
            (*Scen_40_get_mut()).CarryOverPercent = _arg0
        
    });
    (unsafe {
        let mut _arg0: fixed = std::mem::zeroed();
        (unsafe {
            Saturate_18(
                &raw mut _arg0,
                &(*Scen_40_get_mut()).CarryOverPercent,
                1_u32,
            )
        });
        
            (*Scen_40_get_mut()).CarryOverPercent = _arg0
        
    });
    (*Scen_40_get_mut()).CarryOverCap = (unsafe {
        INIClass::Get_Int(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"CarryOverCap".as_ptr(),
            (*Scen_40_get_mut()).CarryOverCap,
        )
    });
    (*Scen_40_get_mut()).IsNoSpyPlane = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"NoSpyPlane".as_ptr(),
            ((*Scen_40_get_mut()).IsNoSpyPlane != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).IsSkipScore = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"SkipScore".as_ptr(),
            ((*Scen_40_get_mut()).IsSkipScore != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).IsOneTimeOnly = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"OneTimeOnly".as_ptr(),
            ((*Scen_40_get_mut()).IsOneTimeOnly != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).IsNoMapSel = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"SkipMapSelect".as_ptr(),
            ((*Scen_40_get_mut()).IsNoMapSel != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).IsTruckCrate = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"TruckCrate".as_ptr(),
            ((*Scen_40_get_mut()).IsTruckCrate != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).IsMoneyTiberium = ((unsafe {
        INIClass::Get_Bool(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"FillSilos".as_ptr(),
            ((*Scen_40_get_mut()).IsMoneyTiberium != 0),
        )
    }) as u32);
    (*Scen_40_get_mut()).Percent = (unsafe {
        INIClass::Get_Int(
            (&raw mut ini) as *mut INIClass,
            BASIC,
            c"Percent".as_ptr(),
            (*Scen_40_get_mut()).Percent,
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
            &raw mut (*Map_117_get_mut()),
            &mut ini,
        )
    });
    (unsafe { Call_Back_50() });
    if (((*Session_116_get_mut()).Type as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        (*PlayerPtr_88_get_mut()) = (unsafe {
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
                &raw mut (*(*PlayerPtr_88_get_mut())),
                (*Scen_40_get_mut()).Difficulty,
            )
        });
        let mut carryover: i32 = 0_i32;
        if (((*Scen_40_get_mut()).CarryOverCap) != (-1_i32)) {
            carryover = (if ((unsafe {
                let _lvalue: i32 =
                    (*Scen_40_get_mut()).CarryOverMoney;
                let mut _rvalue: *const fixed =
                    &(*Scen_40_get_mut()).CarryOverPercent;
                operator_mul_1(_lvalue, _rvalue)
            }) < ((*Scen_40_get_mut())
                .CarryOverCap))
            {
                (unsafe {
                    let _lvalue: i32 =
                        (*Scen_40_get_mut()).CarryOverMoney;
                    let mut _rvalue: *const fixed =
                        &(*Scen_40_get_mut()).CarryOverPercent;
                    operator_mul_1(_lvalue, _rvalue)
                })
            } else {
                ((*Scen_40_get_mut()).CarryOverCap)
            });
        } else {
            carryover = (unsafe {
                let _lvalue: i32 =
                    (*Scen_40_get_mut()).CarryOverMoney;
                let mut _rvalue: *const fixed =
                    &(*Scen_40_get_mut()).CarryOverPercent;
                operator_mul_1(_lvalue, _rvalue)
            });
        }
        (*(*PlayerPtr_88_get_mut())).Credits += carryover;
        (*(*PlayerPtr_88_get_mut()))
            .Control
            .InitialCredits += carryover;
    } else {
        (unsafe { GlyphX_Assign_Houses_145() });
    }
    (*(*PlayerPtr_88_get_mut())).IsHuman = true;
    (*(*PlayerPtr_88_get_mut())).IsPlayerControl = true;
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
            &raw mut (*Base_81_get_mut()),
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
        let mut _arg0: CCFileClass = std::mem::zeroed();
        CCFileClass::construct_1(&raw mut _arg0, c"MISSION.INI".as_ptr());
        INIClass::Load_3(&raw mut mini, &mut _arg0)
    });
    (unsafe {
        let _arg1: *mut c_char = (*Scen_40_get_mut())
            .BriefingText
            .as_mut_ptr();
        let mut _arg2: i32 = (::std::mem::size_of::<[c_char; 1024]>() as i32);
        INIClass::Get_TextBlock(&raw mut mini, (fname).cast_const(), _arg1, _arg2)
    });
    if (((*Scen_40_get_mut()).BriefingText[(0) as usize]
        as i32)
        == (('\0' as c_char) as i32))
    {
        (unsafe {
            let _arg1: *mut c_char =
                (*Scen_40_get_mut())
                    .BriefingText
                    .as_mut_ptr();
            let mut _arg2: i32 = (::std::mem::size_of::<[c_char; 1024]>() as i32);
            INIClass::Get_TextBlock((&raw mut ini) as *mut INIClass, c"Briefing".as_ptr(), _arg1, _arg2)
        });
    }
    (unsafe {
        MapClass::Overpass(&raw mut (*Map_117_get_mut()))
    });
    (unsafe { Call_Back_50() });
    if ((unsafe {
        _stricmp_86(
            ((*Scen_40_get_mut())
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
                        &raw mut (*Map_117_get_mut()),
                        9033_i16,
                    )
                })),
                LandType_LAND_ROCK,
            )
        });
    }
    if ((unsafe {
        _stricmp_86(
            ((*Scen_40_get_mut())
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
                        &raw mut (*Map_117_get_mut()),
                        8482_i16,
                    )
                })),
                LandType_LAND_ROCK,
            )
        });
    }
    if ((unsafe {
        _stricmp_86(
            ((*Scen_40_get_mut())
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
                        &raw mut (*Map_117_get_mut()),
                        11937_i16,
                    )
                })),
                LandType_LAND_RIVER,
            )
        });
    }
    if ((unsafe {
        _stricmp_86(
            ((*Scen_40_get_mut())
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scu13ea.ini".as_ptr(),
        )
    }) == (0))
    {
        let mut trigger: *mut TriggerTypeClass = (unsafe {
            HeapStub_TriggerTypeClass_ptr_::Ptr(
                &raw mut (*TriggerTypes_97_get_mut()),
                11,
            )
        });
        (unsafe {
            TriggerActionClass_TriggerRec::Set_Raw(&raw mut (*trigger).Action1.Trigger, 39)
        });
    }
    if ((unsafe {
        _stricmp_86(
            ((*Scen_40_get_mut())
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
            let mut __p: *mut TriggerTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            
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
            ((*Scen_40_get_mut())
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
                            &raw mut (*Houses_96_get_mut()),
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
            ((*Scen_40_get_mut())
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
            let mut __p: *mut TriggerTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            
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
                        &raw mut (*Buildings_91_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        HeapStub_BuildingClass_ptr_::Ptr(
                            &raw mut (*Buildings_91_get_mut()),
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
            let mut __p: *mut TriggerTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            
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
            ((*Scen_40_get_mut())
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scu46ea.ini".as_ptr(),
        )
    }) == (0))
    {
        (*Scen_40_get_mut()).Waypoint[(20) as usize] =
            9915_i16;
        (*Scen_40_get_mut()).Waypoint[(21) as usize] =
            9919_i16;
        (*(unsafe {
            MapClass::operator_index(
                &raw mut (*Map_117_get_mut()),
                (*Scen_40_get_mut()).Waypoint[(20) as usize],
            )
        }))
        .IsWaypoint = 1;
        (*(unsafe {
            MapClass::operator_index(
                &raw mut (*Map_117_get_mut()),
                (*Scen_40_get_mut()).Waypoint[(21) as usize],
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
            ((*Scen_40_get_mut())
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
            ((*Scen_40_get_mut())
                .ScenarioName
                .as_mut_ptr())
            .cast_const(),
            c"scu35ea.ini".as_ptr(),
        )
    }) == (0))
        || ((unsafe {
            _stricmp_86(
                ((*Scen_40_get_mut())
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
    if (((*Session_116_get_mut()).Type as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        if ((((*Session_116_get_mut())
            .Options
            .AIPlayers)
            + (unsafe {
                HeapStub_SessionPlayerPtr_ptr_::Count(
                    &raw mut (*Session_116_get_mut()).Players,
                )
            }))
            < ((*Rule_43_get_mut()).MaxPlayers))
            && (!(*Debug_Map_85_get_mut()))
        {
            (unsafe { Remove_AI_Players_162() });
        }
        if !(*Debug_Map_85_get_mut()) {
            let mut save_init: i32 =
                (*ScenarioInit_132_get_mut());
            (*ScenarioInit_132_get_mut()) = 0;
            (unsafe {
                Create_Units_163(
                    (unsafe {
                        INIClass::Get_Bool(
                            (&raw mut ini) as *mut INIClass,
                            c"Basic".as_ptr(),
                            c"Official".as_ptr(),
                            false,
                        )
                    }),
                )
            });
            (*ScenarioInit_132_get_mut()) = save_init;
        }
        if (*Session_116_get_mut())
            .Options
            .Goodies
        {
            let mut count: i32 = (if (((*Rule_43_get_mut())
                .CrateMinimum)
                > ((*Session_116_get_mut()).NumPlayers))
            {
                ((*Rule_43_get_mut()).CrateMinimum)
            } else {
                ((*Session_116_get_mut()).NumPlayers)
            });
            count = (if ((count)
                < ((*Rule_43_get_mut()).CrateMaximum))
            {
                (count)
            } else {
                ((*Rule_43_get_mut()).CrateMaximum)
            });
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (count)) {
                    'for_body: {
                        (unsafe {
                            MapClass::Place_Random_Crate(
                                &raw mut (*Map_117_get_mut()),
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        }
    }
    (unsafe { Call_Back_50() });
    (*ScenarioInit_132_get_mut()).postfix_dec();
    return (true);
}
pub unsafe fn Write_Scenario_INI_164(mut fname: *mut c_char) {
    fname = fname;
}
pub unsafe fn Assign_Houses_165() {
    let mut assigned: [i32; 8] = [0_i32; 8];
    let mut color_used: [i32; 8] = [0_i32; 8];
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut house: HousesType = (0 as c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    let mut lowest_color: i32 = 0_i32;
    let mut index: i32 = 0_i32;
    let mut pref_house: HousesType = (0 as c_char);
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
                &raw mut (*Session_116_get_mut()).Players,
            )
        }))
    {
        'for_body: {
            index = 0;
            lowest_color = 255;
            j = 0;
            'loop__5: while ((j)
                < (unsafe {
                    HeapStub_SessionPlayerPtr_ptr_::Count(
                        &raw mut (*Session_116_get_mut())
                            .Players,
                    )
                }))
            {
                'for_body_2: {
                    if (assigned[(j) as usize] != 0) {
                        break 'for_body_2;
                    }
                    if (((*(unsafe {
                        HeapStub_SessionPlayerPtr_ptr_::operator_index(
                            &raw mut (*Session_116_get_mut())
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
                                &raw mut (*Session_116_get_mut())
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
                    &raw mut (*Session_116_get_mut()).Players,
                    index,
                )
            }))
            .Player
            .Color) as usize] = 1;
            house = (((i) + (HousesType_HOUSE_MULTI1 as i32)) as HousesType);
            housep = (unsafe { HouseClass::As_Pointer(house) });
            {
                let mut __tmp_24 = { ((*housep).IniName.as_mut_ptr() as *mut c_void) };
                let mut byte_0 = __tmp_24 as *mut u8;
                for offset in 0..12_usize {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_24
            };
            (unsafe {
                cnc_strncpy(
                    (*housep).IniName.as_mut_ptr(),
                    ((*(unsafe {
                        HeapStub_SessionPlayerPtr_ptr_::operator_index(
                            &raw mut (*Session_116_get_mut())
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
                let mut _arg0: PlayerColorType = (((*(unsafe {
                    HeapStub_SessionPlayerPtr_ptr_::operator_index(
                        &raw mut (*Session_116_get_mut())
                            .Players,
                        index,
                    )
                }))
                .Player
                .Color) as PlayerColorType);
                let _arg1: HousesType = (*(unsafe {
                    HeapStub_SessionPlayerPtr_ptr_::operator_index(
                        &raw mut (*Session_116_get_mut())
                            .Players,
                        index,
                    )
                }))
                .Player
                .House;
                let mut _arg2: i32 = (*Session_116_get_mut())
                    .Options
                    .Credits;
                HouseClass::Init_Data_11(&raw mut (*housep), _arg0, _arg1, _arg2)
            });
            if ((index) == (0)) {
                (*PlayerPtr_88_get_mut()) = housep;
            }
            (*housep).Control.TechLevel =
                (*_build_tech_41_get_mut())
                    [(*BuildLevel_140_get_mut()) as usize];
            (unsafe {
                HouseClass::Assign_Handicap(
                    &raw mut (*housep),
                    (*Scen_40_get_mut()).Difficulty,
                )
            });
            (*(unsafe {
                HeapStub_SessionPlayerPtr_ptr_::operator_index(
                    &raw mut (*Session_116_get_mut()).Players,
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
            &raw mut (*Session_116_get_mut()).Players,
        )
    });
    'loop_: while ((i)
        < ((unsafe {
            HeapStub_SessionPlayerPtr_ptr_::Count(
                &raw mut (*Session_116_get_mut()).Players,
            )
        }) + ((*Session_116_get_mut())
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
            'loop__6: while true {
                color = (unsafe { Random_Pick_125(0, 7) });
                if ((color_used[(color) as usize]) == (false as i32)) {
                    break;
                }
            }
            color_used[(color) as usize] = (true as i32);
            (*housep).IsHuman = false;
            (*housep).IsStarted = true;
            (unsafe {
                cnc_strcpy(
                    (*housep).IniName.as_mut_ptr(),
                    (unsafe { Text_String_146(1003) }).cast_const(),
                )
            });
            if (((*Session_116_get_mut()).Type as i32)
                != (GameType_GAME_NORMAL as i32))
            {
                (*housep).IQ = (*Rule_43_get_mut()).MaxIQ;
            }
            (unsafe {
                HouseClass::Init_Data_11(
                    &raw mut (*housep),
                    ((color) as PlayerColorType),
                    pref_house,
                    (*Session_116_get_mut())
                        .Options
                        .Credits,
                )
            });
            (*housep).Control.TechLevel =
                (*_build_tech_41_get_mut())
                    [(*BuildLevel_140_get_mut()) as usize];
            let mut difficulty: DiffType =
                (*Scen_40_get_mut()).CDifficulty;
            if (((unsafe {
                HeapStub_SessionPlayerPtr_ptr_::Count(
                    &raw mut (*Session_116_get_mut()).Players,
                )
            }) > (1))
                && ((*Rule_43_get_mut()).IsCompEasyBonus))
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
            &raw mut (*Session_116_get_mut()).Players,
        )
    }) + ((*Session_116_get_mut())
        .Options
        .AIPlayers));
    'loop_: while ((i) < ((*Rule_43_get_mut()).MaxPlayers)) {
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
    let mut house: HousesType = (0 as c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    i = 0;
    'loop_: while ((i) < (8)) {
        'for_body: {
            if ((i)
                >= (unsafe {
                    HeapStub_SessionPlayerPtr_ptr_::Count(
                        &raw mut (*Session_116_get_mut())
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReserveInfantryIndex_166_SyncCell<T>(T);
impl<T> std::ops::Deref for ReserveInfantryIndex_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReserveInfantryIndex_166_SyncCell<T> {}
unsafe impl<T> Send for ReserveInfantryIndex_166_SyncCell<T> {}

unsafe fn __static_init_ReserveInfantryIndex_166() -> ReserveInfantryIndex_166_SyncCell<i32> {
    ReserveInfantryIndex_166_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ReserveInfantryIndex_166: std::sync::OnceLock<ReserveInfantryIndex_166_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReserveInfantryIndex_166_get() -> &'static i32 {
    &ReserveInfantryIndex_166.get_or_init(|| unsafe { __static_init_ReserveInfantryIndex_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReserveInfantryIndex_166_get_mut() -> &'static mut i32 {
    let cell = ReserveInfantryIndex_166.get_or_init(|| unsafe { __static_init_ReserveInfantryIndex_166() });
    &mut (*(cell as *const ReserveInfantryIndex_166_SyncCell<i32> as *mut ReserveInfantryIndex_166_SyncCell<i32>)).0
}
pub unsafe fn Reserve_Infantry_167() {
    if ((unsafe {
        HeapStub_InfantryClass_ptr_::Count(
            &raw mut (*Infantry_93_get_mut()),
        )
    }) == (unsafe {
        HeapStub_InfantryClass_ptr_::Length(
            &raw mut (*Infantry_93_get_mut()),
        )
    })) {
        {
            let mut __p = (unsafe {
                HeapStub_InfantryClass_ptr_::Ptr(
                    &raw mut (*Infantry_93_get_mut()),
                    (*ReserveInfantryIndex_166_get_mut()),
                )
            });
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*ReserveInfantryIndex_166_get_mut()) =
            (((*ReserveInfantryIndex_166_get_mut()) + (1))
                % (unsafe {
                    HeapStub_InfantryClass_ptr_::Length(
                        &raw mut (*Infantry_93_get_mut()),
                    )
                }));
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReserveUnitIndex_168_SyncCell<T>(T);
impl<T> std::ops::Deref for ReserveUnitIndex_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReserveUnitIndex_168_SyncCell<T> {}
unsafe impl<T> Send for ReserveUnitIndex_168_SyncCell<T> {}

unsafe fn __static_init_ReserveUnitIndex_168() -> ReserveUnitIndex_168_SyncCell<i32> {
    ReserveUnitIndex_168_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ReserveUnitIndex_168: std::sync::OnceLock<ReserveUnitIndex_168_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReserveUnitIndex_168_get() -> &'static i32 {
    &ReserveUnitIndex_168.get_or_init(|| unsafe { __static_init_ReserveUnitIndex_168() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReserveUnitIndex_168_get_mut() -> &'static mut i32 {
    let cell = ReserveUnitIndex_168.get_or_init(|| unsafe { __static_init_ReserveUnitIndex_168() });
    &mut (*(cell as *const ReserveUnitIndex_168_SyncCell<i32> as *mut ReserveUnitIndex_168_SyncCell<i32>)).0
}
pub unsafe fn Reserve_Unit_169() {
    if ((unsafe {
        HeapStub_UnitClass_ptr_::Count(
            &raw mut (*Units_92_get_mut()),
        )
    }) == (unsafe {
        HeapStub_UnitClass_ptr_::Length(
            &raw mut (*Units_92_get_mut()),
        )
    })) {
        {
            let mut __p = (unsafe {
                HeapStub_UnitClass_ptr_::Ptr(
                    &raw mut (*Units_92_get_mut()),
                    (*ReserveUnitIndex_168_get_mut()),
                )
            });
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*ReserveUnitIndex_168_get_mut()) =
            (((*ReserveUnitIndex_168_get_mut()) + (1))
                % (unsafe {
                    HeapStub_UnitClass_ptr_::Length(
                        &raw mut (*Units_92_get_mut()),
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
    (*ReserveInfantryIndex_166_get_mut()) = {
        (*ReserveUnitIndex_168_get_mut()) = 0;
        (*ReserveUnitIndex_168_get_mut())
    };
    i = 0;
    'loop_: while ((i as usize)
        < ((::std::mem::size_of::<[anon_170; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<anon_170>() as usize))))
    {
        'for_body: {
            if (((*(*PlayerPtr_88_get_mut()))
                .Control
                .TechLevel)
                >= ((*utable_171_get_mut())[(i) as usize]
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
            if (((*(*PlayerPtr_88_get_mut()))
                .Control
                .TechLevel)
                >= ((*itable_174_get_mut())[(i) as usize]
                    .MinLevel))
            {
                i_limit = ((i) + (1));
            }
        }
        i.postfix_inc();
    }
    tot_units = ((((*Session_116_get_mut())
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
            (*num_units_172_get_mut())[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    j = 0;
    i = 0;
    'loop_: while ((i) < (tot_units)) {
        'for_body: {
            (*num_units_172_get_mut())[(j) as usize]
                .postfix_inc();
            j.postfix_inc();
            if ((j) >= (u_limit)) {
                j = 0;
            }
        }
        i.postfix_inc();
    }
    tot_infantry = (((*Session_116_get_mut())
        .Options
        .UnitCount)
        - (tot_units));
    i = 0;
    'loop_: while ((i) < (i_limit)) {
        'for_body: {
            (*num_infantry_175_get_mut())[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    j = 0;
    i = 0;
    'loop_: while ((i) < (tot_infantry)) {
        'for_body: {
            (*num_infantry_175_get_mut())[(j) as usize]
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
        (((*Rule_43_get_mut()).MaxPlayers as usize)
            < ((::std::mem::size_of::<[i16; 26]>() as usize)
                .wrapping_div((::std::mem::size_of::<i16>() as usize))))
    );
    let mut num_waypts: i32 = 0;
    let mut look_for: i32 = (unsafe {
        HeapStub_SessionPlayerPtr_ptr_::Count(
            &raw mut (*Session_116_get_mut()).Players,
        )
    });
    {
        let mut waycount: i32 = 0;
        'loop_: while ((waycount) < (26)) {
            'for_body: {
                if (((*Scen_40_get_mut()).Waypoint
                    [(waycount) as usize] as i32)
                    != (-1_i32))
                {
                    waypts[(num_waypts) as usize] =
                        (*Scen_40_get_mut()).Waypoint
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
                        let _x: i32 = (((*Map_117_get_mut())
                            .MapCellX)
                            + (unsafe {
                                Random_Pick_125(
                                    0,
                                    (((*Map_117_get_mut())
                                        .MapCellWidth)
                                        - (1)),
                                )
                            }));
                        let _y: i32 = (((*Map_117_get_mut())
                            .MapCellY)
                            + (unsafe {
                                Random_Pick_125(
                                    0,
                                    (((*Map_117_get_mut())
                                        .MapCellHeight)
                                        - (1)),
                                )
                            }));
                        XY_Cell_38(_x, _y)
                    });
                    trycell = (unsafe {
                        MapClass::Nearby_Location_16(
                            &raw mut (*Map_117_get_mut()),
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
                + ((*Session_116_get_mut()).MaxPlayers)))
        {
            'for_body: {
                let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                if (hptr).is_null() {
                    break 'for_body;
                }
                if !(*UseGlyphXStartLocations_143_get_mut()) {
                    if ((numtaken) == (0)) {
                        let mut pick: i32 = (unsafe { Random_Pick_125(0, ((num_waypts) - (1))) });
                        centroid = waypts[(pick) as usize];
                        (*hptr).StartLocationOverride = pick;
                        taken[(pick) as usize] = true;
                        numtaken.postfix_inc();
                    } else {
                        let mut score: [i32; 26] = [0_i32; 26];
                        {
                            let mut __tmp_25 = { (score.as_mut_ptr() as *mut c_void) };
                            let mut byte_0 = __tmp_25 as *mut u8;
                            for offset in 0..::std::mem::size_of::<[i32; 26]>() {
                                *byte_0.offset(offset as isize) =
                                    (('\0' as c_char) as i32) as u8;
                            }
                            __tmp_25
                        };
                        {
                            let mut index: i32 = 0;
                            'loop__7: while ((index) < (num_waypts)) {
                                'for_body_3: {
                                    if !(taken[(index) as usize]) {
                                        {
                                            let mut trypoint: i32 = 0;
                                            'loop__8: while ((trypoint) < (num_waypts)) {
                                                'for_body_4: {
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
                            'loop__9: while ((searchindex) < (num_waypts)) {
                                'for_body_5: {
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
                if ((*Session_116_get_mut())
                    .Options
                    .Bases
                    != 0)
                {
                    scaleval = 1;
                    (unsafe { Reserve_Unit_169() });
                    obj = {
                        let mut __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
                        UnitClass::construct_4(__p, UnitType_UNIT_MCV, house);
                        __p as *mut TechnoClass
                    };
                    if !(unsafe {
                        ObjectClass::Unlimbo(
                            (&raw mut (*obj)) as *mut ObjectClass,
                            (unsafe { Cell_Coord_39(centroid) }),
                            DirType_DIR_N,
                        )
                    }) {
                        if !((unsafe { Scan_Place_Object_176(obj as *mut ObjectClass, centroid) }) != 0) {
                            {
                                let mut __p = obj;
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
                        if (*Special_84_get_mut())
                            .IsCaptureTheFlag
                        {
                            (unsafe {
                                HouseClass::Flag_Attach(
                                    &raw mut (*hptr),
                                    (obj as *mut ObjectClass),
                                    true,
                                )
                            });
                        }
                    }
                } else {
                    scaleval = 1;
                }
                i = 0;
                'loop__10: while ((i) < (u_limit)) {
                    'for_body_6: {
                        centerpt = (unsafe { Clip_Scatter_177(centroid, 4) });
                        j = 0;
                        'loop__11: while ((j)
                            < (((*num_units_172_get_mut())
                                [(i) as usize])
                                * (scaleval)))
                        {
                            'for_body_7: {
                                if (((*hptr).ActLike as i32) != (HousesType_HOUSE_USSR as i32))
                                    && (((*hptr).ActLike as i32)
                                        != (HousesType_HOUSE_UKRAINE as i32))
                                {
                                    k = 0;
                                    'loop__12: while ((k) < (2)) {
                                        'for_body_8: {
                                            if (((*utable_171_get_mut())[(i) as usize]
                                                .AllyType
                                                [(k) as usize]
                                                as i32)
                                                != (UnitType_UNIT_NONE as i32))
                                            {
                                                (unsafe { Reserve_Unit_169() });
                                                obj = {
                                                    let mut __p: *mut UnitClass = Box::leak(Box::new(
                                                        std::mem::zeroed(),
                                                    ));
                                                    UnitClass::construct_4(
                                                        __p,
                                                        (*utable_171_get_mut())
                                                            [(i) as usize]
                                                            .AllyType
                                                            [(k) as usize],
                                                        house,
                                                    );
                                                    __p as *mut TechnoClass
                                                };
                                                if !((unsafe {
                                                    Scan_Place_Object_176(obj as *mut ObjectClass, centerpt)
                                                }) != 0)
                                                {
                                                    {
                                                        let mut __p = obj;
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
                                    'loop__13: while ((k) < (2)) {
                                        'for_body_9: {
                                            if (((*utable_171_get_mut())[(i) as usize]
                                                .SovietType
                                                [(k) as usize]
                                                as i32)
                                                != (UnitType_UNIT_NONE as i32))
                                            {
                                                (unsafe { Reserve_Unit_169() });
                                                obj = {
                                                    let mut __p: *mut UnitClass = Box::leak(Box::new(
                                                        std::mem::zeroed(),
                                                    ));
                                                    UnitClass::construct_4(
                                                        __p,
                                                        (*utable_171_get_mut())
                                                            [(i) as usize]
                                                            .SovietType
                                                            [(k) as usize],
                                                        house,
                                                    );
                                                    __p as *mut TechnoClass
                                                };
                                                if !((unsafe {
                                                    Scan_Place_Object_176(obj as *mut ObjectClass, centerpt)
                                                }) != 0)
                                                {
                                                    {
                                                        let mut __p = obj;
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
                'loop__14: while ((i) < (i_limit)) {
                    'for_body_10: {
                        centerpt = (unsafe { Clip_Scatter_177(centroid, 4) });
                        j = 0;
                        'loop__15: while ((j)
                            < (((*num_infantry_175_get_mut())[(i) as usize])
                                * (scaleval)))
                        {
                            'for_body_11: {
                                if (((*hptr).ActLike as i32) != (HousesType_HOUSE_USSR as i32))
                                    && (((*hptr).ActLike as i32)
                                        != (HousesType_HOUSE_UKRAINE as i32))
                                {
                                    k = 0;
                                    'loop__16: while ((k)
                                        < ((*itable_174_get_mut())[(i) as usize]
                                            .AllyCount))
                                    {
                                        'for_body_12: {
                                            (unsafe { Reserve_Infantry_167() });
                                            obj = {
                                                let mut __p: *mut InfantryClass = Box::leak(Box::new(
                                                    std::mem::zeroed(),
                                                ));
                                                InfantryClass::construct_3(
                                                    __p,
                                                    (*itable_174_get_mut())
                                                        [(i) as usize]
                                                        .AllyType,
                                                    house,
                                                );
                                                __p as *mut TechnoClass
                                            };
                                            if !((unsafe { Scan_Place_Object_176(obj as *mut ObjectClass, centerpt) })
                                                != 0)
                                            {
                                                {
                                                    let mut __p = obj;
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
                                    'loop__17: while ((k)
                                        < ((*itable_174_get_mut())[(i) as usize]
                                            .SovietCount))
                                    {
                                        'for_body_13: {
                                            (unsafe { Reserve_Infantry_167() });
                                            obj = {
                                                let mut __p: *mut InfantryClass = Box::leak(Box::new(
                                                    std::mem::zeroed(),
                                                ));
                                                InfantryClass::construct_3(
                                                    __p,
                                                    (*itable_174_get_mut())
                                                        [(i) as usize]
                                                        .SovietType,
                                                    house,
                                                );
                                                __p as *mut TechnoClass
                                            };
                                            if !((unsafe { Scan_Place_Object_176(obj as *mut ObjectClass, centerpt) })
                                                != 0)
                                            {
                                                {
                                                    let mut __p = obj;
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
#[derive(Copy, Clone, Default)]
pub struct anon_170 {
    pub MinLevel: i32,
    pub AllyType: [UnitType; 2],
    pub SovietType: [UnitType; 2],
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct utable_171_SyncCell<T>(T);
impl<T> std::ops::Deref for utable_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for utable_171_SyncCell<T> {}
unsafe impl<T> Send for utable_171_SyncCell<T> {}

unsafe fn __static_init_utable_171() -> utable_171_SyncCell<[anon_170; 4]> {
    utable_171_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static utable_171: std::sync::OnceLock<utable_171_SyncCell<[anon_170; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn utable_171_get() -> &'static [anon_170; 4] {
    &utable_171.get_or_init(|| unsafe { __static_init_utable_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn utable_171_get_mut() -> &'static mut [anon_170; 4] {
    let cell = utable_171.get_or_init(|| unsafe { __static_init_utable_171() });
    &mut (*(cell as *const utable_171_SyncCell<[anon_170; 4]> as *mut utable_171_SyncCell<[anon_170; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct num_units_172_SyncCell<T>(T);
impl<T> std::ops::Deref for num_units_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for num_units_172_SyncCell<T> {}
unsafe impl<T> Send for num_units_172_SyncCell<T> {}

unsafe fn __static_init_num_units_172() -> num_units_172_SyncCell<[i32; 4]> {
    num_units_172_SyncCell(unsafe {  [0_i32; 4] 
    })
}

/// The static, initialised exactly once.
pub static num_units_172: std::sync::OnceLock<num_units_172_SyncCell<[i32; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn num_units_172_get() -> &'static [i32; 4] {
    &num_units_172.get_or_init(|| unsafe { __static_init_num_units_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn num_units_172_get_mut() -> &'static mut [i32; 4] {
    let cell = num_units_172.get_or_init(|| unsafe { __static_init_num_units_172() });
    &mut (*(cell as *const num_units_172_SyncCell<[i32; 4]> as *mut num_units_172_SyncCell<[i32; 4]>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_173 {
    pub MinLevel: i32,
    pub AllyCount: i32,
    pub AllyType: InfantryType,
    pub SovietCount: i32,
    pub SovietType: InfantryType,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct itable_174_SyncCell<T>(T);
impl<T> std::ops::Deref for itable_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for itable_174_SyncCell<T> {}
unsafe impl<T> Send for itable_174_SyncCell<T> {}

unsafe fn __static_init_itable_174() -> itable_174_SyncCell<[anon_173; 3]> {
    itable_174_SyncCell(unsafe { 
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

    })
}

/// The static, initialised exactly once.
pub static itable_174: std::sync::OnceLock<itable_174_SyncCell<[anon_173; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn itable_174_get() -> &'static [anon_173; 3] {
    &itable_174.get_or_init(|| unsafe { __static_init_itable_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn itable_174_get_mut() -> &'static mut [anon_173; 3] {
    let cell = itable_174.get_or_init(|| unsafe { __static_init_itable_174() });
    &mut (*(cell as *const itable_174_SyncCell<[anon_173; 3]> as *mut itable_174_SyncCell<[anon_173; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct num_infantry_175_SyncCell<T>(T);
impl<T> std::ops::Deref for num_infantry_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for num_infantry_175_SyncCell<T> {}
unsafe impl<T> Send for num_infantry_175_SyncCell<T> {}

unsafe fn __static_init_num_infantry_175() -> num_infantry_175_SyncCell<[i32; 3]> {
    num_infantry_175_SyncCell(unsafe {  [0_i32; 3] 
    })
}

/// The static, initialised exactly once.
pub static num_infantry_175: std::sync::OnceLock<num_infantry_175_SyncCell<[i32; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn num_infantry_175_get() -> &'static [i32; 3] {
    &num_infantry_175.get_or_init(|| unsafe { __static_init_num_infantry_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn num_infantry_175_get_mut() -> &'static mut [i32; 3] {
    let cell = num_infantry_175.get_or_init(|| unsafe { __static_init_num_infantry_175() });
    &mut (*(cell as *const num_infantry_175_SyncCell<[i32; 3]> as *mut num_infantry_175_SyncCell<[i32; 3]>)).0
}
pub unsafe fn Scan_Place_Object_176(mut obj: *mut ObjectClass, mut cell: i16) -> i32 {
    let mut dist: i32 = 0_i32;
    let mut rot: FacingType = (0 as c_char);
    let mut fcounter: FacingType = (0 as c_char);
    let mut tryval: i32 = 0_i32;
    let mut newcell: i16 = 0_i16;
    let mut techno: *mut TechnoClass = std::ptr::null_mut();
    let mut skipit: i32 = 0_i32;
    if (unsafe {
        MapClass::In_Radar(
            &raw mut (*Map_117_get_mut()),
            cell,
        )
    }) {
        techno = (unsafe {
            CellClass::Cell_Techno(
                &raw mut (*(unsafe {
                    MapClass::operator_index(
                        &raw mut (*Map_117_get_mut()),
                        cell,
                    )
                })),
            )
        });
        if (!(!(techno).is_null()))
            || (((unsafe { ObjectClass::What_Am_I((&raw mut (*techno)) as *mut ObjectClass) })
                == (RTTIType_RTTI_INFANTRY as i32))
                && ((unsafe { ObjectClass::What_Am_I((&raw mut (*obj)) as *mut ObjectClass) })
                    == (RTTIType_RTTI_INFANTRY as i32)))
        {
            if (unsafe {
                ObjectClass::Unlimbo(
                            (&raw mut (*obj)) as *mut ObjectClass,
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
            'loop__18: while ((tryval) < (2)) {
                'for_body_14: {
                    fcounter = FacingType_FACING_N;
                    'loop__19: while ((fcounter as i32) <= (FacingType_FACING_NW as i32)) {
                        'for_body_15: {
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
                                                &raw mut (*Map_117_get_mut()),
                                                newcell,
                                            )
                                        })),
                                    )
                                });
                                if (!(!(techno).is_null()))
                                    || (((unsafe { ObjectClass::What_Am_I((&raw mut (*techno)) as *mut ObjectClass) })
                                        == (RTTIType_RTTI_INFANTRY as i32))
                                        && ((unsafe { ObjectClass::What_Am_I((&raw mut (*obj)) as *mut ObjectClass) })
                                            == (RTTIType_RTTI_INFANTRY as i32)))
                                {
                                    if (unsafe {
                                        ObjectClass::Unlimbo(
                            (&raw mut (*obj)) as *mut ObjectClass,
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
    xmin = (*Map_117_get_mut()).MapCellX;
    xmax =
        (((xmin) + ((*Map_117_get_mut()).MapCellWidth)) - (1));
    ymin = (*Map_117_get_mut()).MapCellY;
    ymax = (((ymin) + ((*Map_117_get_mut()).MapCellHeight))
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
    xmin = (*Map_117_get_mut()).MapCellX;
    xmax =
        (((xmin) + ((*Map_117_get_mut()).MapCellWidth)) - (1));
    ymin = (*Map_117_get_mut()).MapCellY;
    ymax = (((ymin) + ((*Map_117_get_mut()).MapCellHeight))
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
    mut name: *const c_char,
    scenario: *mut i32,
    player: *mut ScenarioPlayerEnum,
    dir: *mut ScenarioDirEnum,
    var: *mut ScenarioVarEnum,
) {
    if (name).is_null() {
        return;
    }
    let mut buf: [c_char; 3] = [(0 as c_char); 3];
    {
        let mut __tmp_26 = { (buf.as_mut_ptr() as *mut c_void) };
        let mut __tmp_27 =
            { ((&(*name.offset((3) as isize)) as *const c_char) as *const c_void) };
        if 2_usize != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_27, __tmp_26, 2_usize)
        }
        __tmp_26
    };
    buf[(2) as usize] = ('\0' as c_char);
    (*scenario) = (unsafe { cnc_atoi((buf.as_mut_ptr()).cast_const()) });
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
    if (((*name.offset((5) as isize)) as i32) == (('E' as c_char) as i32)) {
        (*dir) = ScenarioDirEnum_SCEN_DIR_EAST;
    } else {
        (*dir) = ScenarioDirEnum_SCEN_DIR_WEST;
    }
    (*var) = ScenarioVarEnum_SCEN_VAR_A;
    (*var) = (((((*name.offset((6) as isize)) as i32) - (('A' as c_char) as i32))
        + (ScenarioVarEnum_SCEN_VAR_A as i32)) as ScenarioVarEnum);
}
pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_0_get();
    *_1_2_23_get();
    *_1_3_24_get();
    *_1_4_25_get();
    *_3_4_26_get();
    *_2_3_27_get();
    let _ = OriginalPalette_112_get();
    let _ = GamePalette_113_get();
    let _ = Options_114_get();
    let _ = Theme_115_get();
    let _ = Session_116_get();
    let _ = Map_117_get();
    let _ = ColorRemaps_118_get();
    let _ = Triggers_111_get();
    let _ = Sidebar_109_get();
    *RequiredCD_129_get();
    *IsTanyaDead_130_get();
    *SaveTanya_131_get();
    *ScenarioInit_132_get();
    *PreserveVQAScreen_141_get();
    *SpawnedFromWChat_142_get();
    *UseGlyphXStartLocations_143_get();
    let _ = Scen_40_get();
    *RuleINI_42_get();
    let _ = Rule_43_get();
    *VisiblePage_44_get();
    *HidPage_45_get();
    *SeenPage_46_get();
    *SeenBuff_47_get();
    *BlackPalette_48_get();
    *Keyboard_49_get();
    *GameActive_55_get();
    *FontHeight_56_get();
    *FontYSpacing_57_get();
    *CountDownTimer_58_get();
    *ScenarioCRC_59_get();
    *VQName_60_get();
    *PlayerPtr_88_get();
    *Buildings_91_get();
    *Units_92_get();
    *Infantry_93_get();
    *Vessels_94_get();
    *Aircraft_95_get();
    *Houses_96_get();
    *TriggerTypes_97_get();
    *InfantryTypes_98_get();
    *MapTriggers_99_get();
    *LogicTriggers_100_get();
    *HouseTriggers_101_get();
    *Carryover_103_get();
    *AllSurfaces_79_get();
    *Score_80_get();
    *Base_81_get();
    *Logic_82_get();
    *CurrentObject_83_get();
    *Special_84_get();
    *Debug_Map_85_get();
    *_ShapeBuffer_139_get();
    *BuildLevel_140_get();
    *RunningAsDLL_54_get();
    *NewINIFormat_74_get();
    *_build_tech_41_get();
    *ReserveInfantryIndex_166_get();
    *ReserveUnitIndex_168_get();
}
