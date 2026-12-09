use std::ffi::{c_void};
#[repr(C)]
#[derive(Clone)]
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
        let __len = unit_count.max(0) as usize;
        (*this).UnitTotals = if __len == 0 {
            std::ptr::null_mut()
        } else {
            std::alloc::alloc(std::alloc::Layout::array::<i32>(__len).unwrap()) as *mut i32
        };
        (*this).UnitCount = unit_count;
        (*this).InNetworkFormat = 0;
        (unsafe { UnitTrackerClass::Clear_Unit_Total(this) });
    }
pub unsafe fn Get_Unit_Count(this: *mut Self) -> i32 {
        return ((*this).UnitCount);
    }
pub unsafe fn Increment_Unit_Total(this: *mut Self, mut unit_type: i32) {
        (*(*this).UnitTotals.offset((unit_type) as isize)).postfix_inc();
    }
pub unsafe fn Decrement_Unit_Total(this: *mut Self, mut unit_type: i32) {
        (*(*this).UnitTotals.offset((unit_type) as isize)).postfix_dec();
    }
pub unsafe fn Get_All_Totals(this: *mut Self) -> *mut i32 {
        return ((*this).UnitTotals);
    }
pub unsafe fn Clear_Unit_Total(this: *mut Self) {
        {
            let mut __tmp_0 = { ((*this).UnitTotals as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..((*this).UnitCount as usize)
                .wrapping_mul((::std::mem::size_of::<i32>() as usize))
            {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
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

// ---------------------------------------------------------------------------
// The shipped destructor and the private format flag. `delete UnitTotals` (the
// source's own non-array spelling) frees the allocation the constructor made;
// `InNetworkFormat` has no shipped accessor, so the differential reads it here.
// ---------------------------------------------------------------------------

impl UnitTrackerClass {
    pub unsafe fn destructor(&mut self) {
        if !self.UnitTotals.is_null() {
            let __len = self.UnitCount.max(0) as usize;
            std::alloc::dealloc(
                self.UnitTotals as *mut u8,
                std::alloc::Layout::array::<i32>(__len).unwrap(),
            );
            self.UnitTotals = std::ptr::null_mut();
        }
    }

    pub unsafe fn In_Network_Format(this: *mut Self) -> i32 {
        (*this).InNetworkFormat
    }
}

