extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct NoInitClass {}
impl DefaultConstructibleUnsafe for NoInitClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for NoInitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NoInitClass = <NoInitClass>::zero_init();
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
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct FootClass {
    pub Next: *mut FootClass,
    pub LimboCalls: i32,
    pub IsInLimbo: u8,
}
impl FootClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).LimboCalls).write(0);
        (&raw mut (*this).IsInLimbo).write(0_u8);
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        (*this).LimboCalls.postfix_inc();
        (*this).IsInLimbo = 1_u8;
        return (true);
    }
}
impl DefaultConstructibleUnsafe for FootClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).LimboCalls).write(0);
        (&raw mut (*this).IsInLimbo).write(0_u8);
    }
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = <FootClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct CargoClass {
    Quantity: u8,
    CargoHold: *mut FootClass,
}
impl CargoClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Quantity).write(0_u8);
        (&raw mut (*this).CargoHold).write(std::ptr::null_mut());
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn How_Many(this: *const Self) -> i32 {
        return ((*this).Quantity as i32);
    }
    pub unsafe fn Is_Something_Attached(this: *const Self) -> bool {
        return (!(((*this).CargoHold).is_null()));
    }
}
impl DefaultConstructibleUnsafe for CargoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Quantity).write(0_u8);
        (&raw mut (*this).CargoHold).write(std::ptr::null_mut());
    }
}
impl DestructibleUnsafe for CargoClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).CargoHold = std::ptr::null_mut();
    }
}
impl CargoClass {
    pub unsafe fn Attach(this: *mut Self, mut object: *mut FootClass) {
        if (object).is_null() {
            return;
        }
        (unsafe { FootClass::Limbo(&raw mut (*object)) });
        let mut o: *mut FootClass = (*object).Next;
        'loop_: while !((o).is_null()) {
            if ((*o).Next as *mut ::libc::c_void).is_null() {
                break;
            }
            o = (*o).Next;
        }
        if !((o).is_null()) {
            (*o).Next = (*this).CargoHold;
        } else {
            (*object).Next = (*this).CargoHold;
        }
        (*this).CargoHold = object;
        (*this).Quantity = 0_u8;
        object = (*this).CargoHold;
        'loop_: while !((object).is_null()) {
            (*this).Quantity.postfix_inc();
            object = ((*object).Next as *mut FootClass);
        }
    }
}
impl CargoClass {
    pub unsafe fn Detach_Object(this: *mut Self) -> *mut FootClass {
        let mut unit: *mut FootClass =
            (unsafe { CargoClass::Attached_Object((this).cast_const()) });
        if !((unit).is_null()) {
            (*this).CargoHold = ((*unit).Next as *mut FootClass);
            (*unit).Next = std::ptr::null_mut();
            (*this).Quantity.postfix_dec();
        }
        return (unit as *mut FootClass);
    }
}
impl CargoClass {
    pub unsafe fn Attached_Object(this: *const Self) -> *mut FootClass {
        if (unsafe { CargoClass::Is_Something_Attached(this) }) {
            return ((*this).CargoHold);
        }
        return std::ptr::null_mut();
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
