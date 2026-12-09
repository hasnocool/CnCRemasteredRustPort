extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct, value)]
pub struct UnitTrackerClass {
    UnitTotals: *mut i32,
    UnitCount: i32,
    InNetworkFormat: i32,
}
impl UnitTrackerClass {
    pub unsafe fn construct(this: *mut Self, mut unit_count: i32) {
        (&raw mut (*this).UnitTotals).write(std::ptr::null_mut());
        (&raw mut (*this).UnitCount).write(0_i32);
        (&raw mut (*this).InNetworkFormat).write(0_i32);
        (*this).UnitTotals = Box::leak(
            (0..(unit_count as usize))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>(),
        );
        (*this).UnitCount = unit_count;
        (*this).InNetworkFormat = 0;
        (unsafe { UnitTrackerClass::Clear_Unit_Total(this) });
    }
    pub unsafe fn Get_Unit_Count(this: *mut Self) -> i32 {
        return ((*this).UnitCount);
    }
}
impl UnitTrackerClass {}
impl DestructibleUnsafe for UnitTrackerClass {
    unsafe fn destroy(this: *mut Self) {
        {
            let __p = (*this).UnitTotals;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl UnitTrackerClass {
    pub unsafe fn Increment_Unit_Total(this: *mut Self, mut unit_type: i32) {
        (*(*this).UnitTotals.offset((unit_type) as isize)).postfix_inc();
    }
}
impl UnitTrackerClass {
    pub unsafe fn Decrement_Unit_Total(this: *mut Self, mut unit_type: i32) {
        (*(*this).UnitTotals.offset((unit_type) as isize)).postfix_dec();
    }
}
impl UnitTrackerClass {
    pub unsafe fn Get_All_Totals(this: *mut Self) -> *mut i32 {
        return ((*this).UnitTotals);
    }
}
impl UnitTrackerClass {
    pub unsafe fn Clear_Unit_Total(this: *mut Self) {
        {
            let mut __tmp_0 = { ((*this).UnitTotals as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..((*this).UnitCount as usize)
                .wrapping_mul((::std::mem::size_of::<i32>() as usize))
            {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
impl UnitTrackerClass {
    pub unsafe fn To_Network_Format(this: *mut Self) {
        if !((*this).InNetworkFormat != 0) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < ((*this).UnitCount)) {
                    'for_body: {
                        (*(*this).UnitTotals.offset((i) as isize)) =
                            ((u32::to_be(((*(*this).UnitTotals.offset((i) as isize)) as u32)))
                                as i32);
                    }
                    i.postfix_inc();
                }
            }
        }
        (*this).InNetworkFormat = 1;
    }
}
impl UnitTrackerClass {
    pub unsafe fn To_PC_Format(this: *mut Self) {
        if ((*this).InNetworkFormat != 0) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < ((*this).UnitCount)) {
                    'for_body: {
                        (*(*this).UnitTotals.offset((i) as isize)) =
                            ((u32::from_be(((*(*this).UnitTotals.offset((i) as isize)) as u32)))
                                as i32);
                    }
                    i.postfix_inc();
                }
            }
        }
        (*this).InNetworkFormat = 0;
    }
}
impl UnitTrackerClass {
    pub unsafe fn Get_Unit_Total(this: *mut Self, mut unit_type: i32) -> i32 {
        if ((*this).UnitTotals).is_null() {
            return 0;
        }
        if ((unit_type) >= (0)) && ((unit_type) < ((*this).UnitCount)) {
            return (*(*this).UnitTotals.offset((unit_type) as isize));
        }
        return 0;
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
