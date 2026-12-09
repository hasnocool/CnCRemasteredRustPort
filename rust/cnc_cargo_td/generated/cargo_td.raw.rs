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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ObjectClass {
    pub Next: *mut ObjectClass,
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
pub struct FootClass {
    pub Id: i32,
    pub LimboCalls: i32,
}
impl FootClass {
    pub unsafe fn Limbo(this: *mut Self) {
        (*this).LimboCalls.postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CargoClass {
    Quantity: u8,
    CargoHold: *mut FootClass,
}
impl CargoClass {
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
        (*this).Quantity = 0_u8;
        (*this).CargoHold = std::ptr::null_mut();
    }
}
impl Default for CargoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CargoClass = <CargoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl CargoClass {
    pub unsafe fn Attach(this: *mut Self, mut object: *mut FootClass) {
        if !(!(object).is_null()) {
            return;
        }
        (unsafe { FootClass::Limbo(&raw mut (*object)) });
        let mut o: *mut ObjectClass = (*object).Next;
        'loop_: while !(o).is_null() {
            if !(!((*o).Next).is_null()) {
                break;
            }
            o = (*o).Next;
        }
        if !(o).is_null() {
            (*o).Next = (*this).CargoHold;
        } else {
            (*object).Next = (*this).CargoHold;
        }
        (*this).CargoHold = object;
        (*this).Quantity = 0_u8;
        object = (*this).CargoHold;
        'loop_: while !(object).is_null() {
            (*this).Quantity.postfix_inc();
            object = ((*object).Next as *mut FootClass);
        }
    }
}
impl CargoClass {
    pub unsafe fn Detach_Object(this: *mut Self) -> *mut FootClass {
        let mut unit: *mut FootClass =
            (unsafe { CargoClass::Attached_Object((this).cast_const()) });
        if !(unit).is_null() {
            (*this).CargoHold = ((*unit).Next as *mut FootClass);
            (*unit).Next = std::ptr::null_mut();
            (*this).Quantity.postfix_dec();
        }
        return (unit);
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
