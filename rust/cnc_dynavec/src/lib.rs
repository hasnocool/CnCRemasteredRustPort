//! `DynamicVectorClass<T>` from `REDALERT/DYNAVEC.CPP`, translated.
//!
//! The shipped file is compiled out (`#if (0)` wraps it whole; measured
//! 0 own live lines), so the extraction resurrects its bodies verbatim
//! apart from de-templating `T` to the concrete `unsigned char` element
//! (cpp2rust has no template support; the `cnc_vector` precedent). The
//! shipped facts pinned in `tests/parity.rs` and
//! `cpp/harness/dynavec_diff.cpp`:
//!
//! * the constructor sets `GrowthStep = 10` and `ActiveCount = 0`;
//! * `Add`/`Add_Head` grow by `GrowthStep` only when the vector owns its
//!   storage (`IsAllocated`) or has no maximum yet (`!VectorMax`), and
//!   refuse otherwise (`DYNAVEC.CPP:158-185,204-236`);
//! * `Resize` clamps `ActiveCount` to the new length (`:101-109`);
//! * `ID` scans only the active prefix (`:130-137`);
//! * `Delete(index)` shifts the tail down; `Delete(object)` deletes by
//!   `ID` (`:255-297`).
//!
//! `tools/patch_dynavec_output.py` flattens the dropped base class back
//! into the derived struct (base-first layout, as shipped).

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

pub mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// One `DynamicVectorClass<unsigned char>`.
pub struct DynamicVector {
    raw: *mut generated::DynamicVectorClass,
}

impl DynamicVector {
    fn alloc() -> Self {
        Self {
            raw: Box::into_raw(Box::new(unsafe {
                std::mem::zeroed::<generated::DynamicVectorClass>()
            })),
        }
    }

    /// `DynamicVectorClass(size)` over owned storage.
    pub fn new(size: u32) -> Self {
        let v = Self::alloc();
        unsafe { generated::DynamicVectorClass::construct(v.raw, size, std::ptr::null()) };
        v
    }

    /// `DynamicVectorClass(size, array)` over caller storage.
    ///
    /// # Safety
    /// `array` must hold `size` elements and outlive the vector; the
    /// vector never frees it (`IsAllocated` stays false).
    pub unsafe fn from_array(array: *const u8, size: u32) -> Self {
        let v = Self::alloc();
        generated::DynamicVectorClass::construct(v.raw, size, array);
        v
    }

    pub fn add(&mut self, value: u8) -> bool {
        unsafe { generated::DynamicVectorClass::Add(self.raw, &value) != 0 }
    }

    pub fn add_head(&mut self, value: u8) -> bool {
        unsafe { generated::DynamicVectorClass::Add_Head(self.raw, &value) != 0 }
    }

    pub fn delete_value(&mut self, value: u8) -> bool {
        unsafe { generated::DynamicVectorClass::Delete_7(self.raw, &value) != 0 }
    }

    pub fn delete_index(&mut self, index: i32) -> bool {
        unsafe { generated::DynamicVectorClass::Delete_8(self.raw, index) != 0 }
    }

    /// Index of the first active element equal to `value`, or -1.
    pub fn id(&self, value: u8) -> i32 {
        unsafe { generated::DynamicVectorClass::ID_13(self.raw, &value) }
    }

    pub fn count(&self) -> i32 {
        unsafe { generated::DynamicVectorClass::Count(self.raw) }
    }

    pub fn length(&self) -> u32 {
        unsafe { generated::VectorClass::Length(self.raw.cast::<generated::VectorClass>()) }
    }

    pub fn get(&self, index: u32) -> u8 {
        unsafe {
            *generated::VectorClass::operator_index_6(
                self.raw.cast::<generated::VectorClass>(),
                index,
            )
        }
    }

    pub fn set(&mut self, index: u32, value: u8) {
        unsafe {
            *generated::VectorClass::operator_index_6(
                self.raw.cast::<generated::VectorClass>(),
                index,
            ) = value;
        }
    }

    pub fn resize(&mut self, newsize: u32) -> bool {
        unsafe {
            generated::DynamicVectorClass::Resize(self.raw, newsize, std::ptr::null()) != 0
        }
    }

    /// `Resize(newsize, array)` over caller storage.
    ///
    /// # Safety
    /// `array` must hold `newsize` elements and outlive the vector.
    pub unsafe fn resize_with_array(&mut self, newsize: u32, array: *const u8) -> bool {
        generated::DynamicVectorClass::Resize(self.raw, newsize, array) != 0
    }

    pub fn clear(&mut self) {
        unsafe { generated::DynamicVectorClass::Clear(self.raw) }
    }

    pub fn delete_all(&mut self) {
        unsafe { generated::DynamicVectorClass::Delete_All(self.raw) }
    }

    pub fn growth_step(&self) -> i32 {
        unsafe { generated::DynamicVectorClass::Growth_Step(self.raw) }
    }

    pub fn set_growth_step(&mut self, step: i32) -> i32 {
        unsafe { generated::DynamicVectorClass::Set_Growth_Step(self.raw, step) }
    }
}

impl Drop for DynamicVector {
    fn drop(&mut self) {
        unsafe {
            generated::DynamicVectorClass::Clear(self.raw);
            let _ = Box::from_raw(self.raw);
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_dynavec_new(size: u32) -> *mut DynamicVector {
    Box::into_raw(Box::new(DynamicVector::new(size)))
}

/// # Safety
/// `array` must hold `size` elements and outlive the vector.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_new_with_array(
    size: u32,
    array: *const u8,
) -> *mut DynamicVector {
    Box::into_raw(Box::new(DynamicVector::from_array(array, size)))
}

/// # Safety
/// `v` must come from `cnc_dynavec_new`/`_with_array`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_destroy(v: *mut DynamicVector) {
    if !v.is_null() {
        let _ = Box::from_raw(v);
    }
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_add(v: *mut DynamicVector, value: i32) -> i32 {
    (*v).add(value as u8) as i32
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_add_head(v: *mut DynamicVector, value: i32) -> i32 {
    (*v).add_head(value as u8) as i32
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_delete_value(v: *mut DynamicVector, value: i32) -> i32 {
    (*v).delete_value(value as u8) as i32
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_delete_index(v: *mut DynamicVector, index: i32) -> i32 {
    (*v).delete_index(index) as i32
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_id(v: *mut DynamicVector, value: i32) -> i32 {
    (*v).id(value as u8)
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_count(v: *mut DynamicVector) -> i32 {
    (*v).count()
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_length(v: *mut DynamicVector) -> u32 {
    (*v).length()
}

/// # Safety
/// `v` must be live and `index` inside the storage.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_get(v: *mut DynamicVector, index: u32) -> i32 {
    (*v).get(index) as i32
}

/// # Safety
/// `v` must be live and `index` inside the storage.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_set(v: *mut DynamicVector, index: u32, value: i32) {
    (*v).set(index, value as u8)
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_resize(v: *mut DynamicVector, newsize: u32) -> i32 {
    (*v).resize(newsize) as i32
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_clear(v: *mut DynamicVector) {
    (*v).clear()
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_delete_all(v: *mut DynamicVector) {
    (*v).delete_all()
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_growth_step(v: *mut DynamicVector) -> i32 {
    (*v).growth_step()
}

/// # Safety
/// `v` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_set_growth_step(v: *mut DynamicVector, step: i32) -> i32 {
    (*v).set_growth_step(step)
}

/// # Safety
/// `v` must be live and `index` inside the storage.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_elem_ptr(v: *mut DynamicVector, index: u32) -> *const u8 {
    generated::VectorClass::operator_index_7(
        (*v).raw.cast::<generated::VectorClass>(),
        index,
    )
}

/// # Safety
/// `v` must be live and `ptr` must point into its storage.
#[no_mangle]
pub unsafe extern "C" fn cnc_dynavec_id_ptr(v: *mut DynamicVector, ptr: *const u8) -> i32 {
    generated::DynamicVectorClass::ID_12((*v).raw, ptr)
}

#[test]
fn the_crate_is_wired() {
    let mut v = DynamicVector::new(0);
    assert_eq!(v.growth_step(), 10);
    assert!(v.add(7));
    assert_eq!(v.id(7), 0);
}
