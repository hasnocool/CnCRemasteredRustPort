#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {
    pub Next: *mut ObjectClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FootClass {
    pub Next: *mut ObjectClass,
    pub Id: i32,
    pub LimboCalls: i32,
}
impl FootClass {
    pub unsafe fn Limbo(this: *mut Self) {
        (*this).LimboCalls.postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CargoClass {
    pub Quantity: u8,
    pub CargoHold: *mut FootClass,
}
impl CargoClass {
    /// The shipped inline constructor: `{Quantity = 0; CargoHold = 0;}`.
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).Quantity).write(0_u8);
        (&raw mut (*this).CargoHold).write(std::ptr::null_mut());
    }
}
impl CargoClass {
pub unsafe fn AI(this: *mut Self) {}
pub unsafe fn How_Many(this: *const Self) -> i32 {
        return ((*this).Quantity as i32);
    }
pub unsafe fn Is_Something_Attached(this: *const Self) -> bool {
        return (!(((*this).CargoHold).is_null()));
    }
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
            (*o).Next = (*this).CargoHold as *mut ObjectClass;
        } else {
            (*object).Next = (*this).CargoHold as *mut ObjectClass;
        }
        (*this).CargoHold = object;
        (*this).Quantity = 0_u8;
        object = (*this).CargoHold;
        'loop_: while !(object).is_null() {
            (*this).Quantity.postfix_inc();
            object = ((*object).Next as *mut FootClass);
        }
    }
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
pub unsafe fn Attached_Object(this: *const Self) -> *mut FootClass {
        if (unsafe { CargoClass::Is_Something_Attached(this) }) {
            return ((*this).CargoHold);
        }
        return std::ptr::null_mut();
    }
}
impl Default for CargoClass {
    fn default() -> Self {
        unsafe {
            let mut __v: CargoClass = std::mem::zeroed();
            CargoClass::construct(&raw mut __v);
            __v
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
