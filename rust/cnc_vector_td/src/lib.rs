//! `BooleanVectorClass` from `TIBERIANDAWN/VECTOR.CPP`.
//!
//! The unit packs an array of booleans into bytes, eight flags per byte. The
//! shipped `VECTOR.CPP` compiles its `VectorClass<T>` template bodies out
//! (`#if (0)`, kept verbatim in the extraction), so the live code is exactly
//! `BooleanVectorClass`'s constructors, assignment, equality, `Resize`,
//! `Clear`, `Reset`, `Set` and `Fixup`, over `VectorClass<unsigned char>`.
//! Measured: **77 own live lines**, class set `['BooleanVectorClass']`.
//!
//! The extraction de-templates the member to the concrete `ByteVector`
//! (`cpp/extracted/vector/vectorstub.h`) and spells `JSHELL.H`'s four 32-bit
//! bit primitives in C and Rust. The shipped facts pinned in `tests/parity.rs`
//! and `cpp/harness/vector_diff.rs`:
//!
//! * the size is rounded up to bytes, `(size + 7) / 8` (`:411-412`);
//! * `Resize` clears only the newly added bits, `oldsize .. size`, and leaves
//!   the rest of the packed array intact (`:503-559`);
//! * `Reset`/`Set` write `0x00`/`0xFF` over the whole byte array (`:583-604`,
//!   `:606-634`);
//! * `Fixup` writes the pending `Copy` back through `Set_Bit` before fetching
//!   a new bit (`:636-665`);
//! * `First_False`/`First_True` return the first matching bit or `-1` when it
//!   is past `BitCount` (`:371-399`).
//!
//! The C ABI below is what `cpp/harness/vector_diff.cpp` drives on both sides;
//! `tests/parity.rs` pins the same values read off the shipped source.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
pub mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// One `BooleanVectorClass`.
///
/// The Rust object is the generated class; this wrapper owns it and offers the
/// shipped operations in safe Rust.
pub struct BooleanVector {
    raw: *mut BooleanVectorClass,
}

impl BooleanVector {
    /// `BooleanVectorClass(unsigned size)` -- allocate the packed array.
    pub fn new(size: u32) -> Self {
        let raw = Box::into_raw(Box::new(unsafe {
            std::mem::zeroed::<BooleanVectorClass>()
        }));
        unsafe {
            BooleanVectorClass::construct(raw, size, std::ptr::null_mut());
        }
        BooleanVector { raw }
    }

    /// `BooleanVectorClass(unsigned size, unsigned char *array)` -- the caller
    /// owns the packed array. `buffer` must hold at least `(size + 7) / 8`
    /// bytes.
    pub fn with_buffer(size: u32, buffer: &mut [u8]) -> Self {
        let needed = size.div_ceil(8) as usize;
        assert!(
            buffer.len() >= needed,
            "buffer too small for the boolean vector"
        );
        let raw = Box::into_raw(Box::new(unsafe {
            std::mem::zeroed::<BooleanVectorClass>()
        }));
        unsafe {
            BooleanVectorClass::construct(raw, size, buffer.as_mut_ptr());
        }
        BooleanVector { raw }
    }

    /// `BooleanVectorClass(BooleanVectorClass const &)`.
    pub fn from_copy(other: &BooleanVector) -> Self {
        let raw = Box::into_raw(Box::new(unsafe {
            std::mem::zeroed::<BooleanVectorClass>()
        }));
        unsafe {
            BooleanVectorClass::copy_construct(raw, other.raw);
        }
        BooleanVector { raw }
    }

    /// `BooleanVectorClass::operator =`.
    pub fn assign(&mut self, other: &BooleanVector) {
        unsafe { BooleanVectorClass::copy_assign(self.raw, other.raw) };
    }

    /// `BooleanVectorClass::Length`.
    pub fn length(&self) -> i32 {
        unsafe { BooleanVectorClass::Length(self.raw) }
    }

    /// `BooleanVectorClass::Resize`.
    pub fn resize(&mut self, size: u32) -> bool {
        unsafe { BooleanVectorClass::Resize(self.raw, size) != 0 }
    }

    /// `BooleanVectorClass::Clear`.
    pub fn clear(&mut self) {
        unsafe { BooleanVectorClass::Clear(self.raw) }
    }

    /// `BooleanVectorClass::Reset` -- every flag false.
    pub fn reset(&mut self) {
        unsafe { BooleanVectorClass::Reset(self.raw) }
    }

    /// `BooleanVectorClass::Set` -- every flag true.
    pub fn set_all(&mut self) {
        unsafe { BooleanVectorClass::Set(self.raw) }
    }

    /// `BooleanVectorClass::Is_True`.
    pub fn is_true(&self, index: i32) -> bool {
        unsafe { BooleanVectorClass::Is_True(self.raw, index) }
    }

    /// `BooleanVectorClass::First_False`.
    pub fn first_false(&self) -> i32 {
        unsafe { BooleanVectorClass::First_False(self.raw) }
    }

    /// `BooleanVectorClass::First_True`.
    pub fn first_true(&self) -> i32 {
        unsafe { BooleanVectorClass::First_True(self.raw) }
    }

    /// `BooleanVectorClass::operator[]`.
    pub fn get(&self, index: i32) -> bool {
        unsafe { *BooleanVectorClass::operator_index_11(self.raw, index) }
    }

    /// `BooleanVectorClass::operator[] = value`.
    pub fn set(&mut self, index: i32, value: bool) {
        unsafe {
            *BooleanVectorClass::operator_index_11(self.raw, index) = value;
        }
    }

    /// `BooleanVectorClass::operator ==`.
    pub fn equals(&mut self, other: &mut BooleanVector) -> bool {
        unsafe { BooleanVectorClass::operator_eq(self.raw, other.raw) != 0 }
    }

    pub fn bit_count(&self) -> i32 {
        unsafe { BooleanVectorClass::stub_bit_count(self.raw) }
    }

    pub fn last_index(&self) -> i32 {
        unsafe { BooleanVectorClass::stub_last_index(self.raw) }
    }

    pub fn copy_value(&self) -> bool {
        unsafe { BooleanVectorClass::stub_copy(self.raw) }
    }

    pub fn array_len(&self) -> u32 {
        unsafe { BooleanVectorClass::stub_array_len(self.raw) }
    }

    pub fn byte(&self, index: u32) -> u8 {
        unsafe { BooleanVectorClass::stub_byte(self.raw, index) }
    }
}

impl Drop for BooleanVector {
    fn drop(&mut self) {
        unsafe {
            BooleanVectorClass::destructor(self.raw);
            drop(Box::from_raw(self.raw));
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_vector_td_new(size: u32) -> *mut BooleanVector {
    Box::into_raw(Box::new(BooleanVector::new(size)))
}

/// # Safety
/// `object` must come from `cnc_vector_td_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_destroy(object: *mut BooleanVector) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}

/// # Safety
/// `buffer` must hold at least `(size + 7) / 8` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_new_with_buffer(
    size: u32,
    buffer: *mut u8,
) -> *mut BooleanVector {
    let needed = size.div_ceil(8) as usize;
    let slice = std::slice::from_raw_parts_mut(buffer, needed);
    Box::into_raw(Box::new(BooleanVector::with_buffer(size, slice)))
}

/// # Safety
/// `source` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_copy(source: *mut BooleanVector) -> *mut BooleanVector {
    Box::into_raw(Box::new(BooleanVector::from_copy(&*source)))
}

/// # Safety
/// `object` and `source` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_assign(
    object: *mut BooleanVector,
    source: *mut BooleanVector,
) {
    (*object).assign(&*source);
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_length(object: *mut BooleanVector) -> i32 {
    (*object).length()
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_resize(object: *mut BooleanVector, size: u32) -> i32 {
    (*object).resize(size) as i32
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_clear(object: *mut BooleanVector) {
    (*object).clear();
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_reset(object: *mut BooleanVector) {
    (*object).reset();
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_set_all(object: *mut BooleanVector) {
    (*object).set_all();
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_is_true(object: *mut BooleanVector, index: i32) -> i32 {
    (*object).is_true(index) as i32
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_first_false(object: *mut BooleanVector) -> i32 {
    (*object).first_false()
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_first_true(object: *mut BooleanVector) -> i32 {
    (*object).first_true()
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_get(object: *mut BooleanVector, index: i32) -> i32 {
    (*object).get(index) as i32
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_set(object: *mut BooleanVector, index: i32, value: i32) {
    (*object).set(index, value != 0);
}

/// # Safety
/// `object` and `other` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_eq(
    object: *mut BooleanVector,
    other: *mut BooleanVector,
) -> i32 {
    (*object).equals(&mut *other) as i32
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_bit_count(object: *mut BooleanVector) -> i32 {
    (*object).bit_count()
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_last_index(object: *mut BooleanVector) -> i32 {
    (*object).last_index()
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_copy_value(object: *mut BooleanVector) -> i32 {
    (*object).copy_value() as i32
}

/// # Safety
/// `object` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_array_len(object: *mut BooleanVector) -> u32 {
    (*object).array_len()
}

/// # Safety
/// `object` must be live and `index` inside the packed array.
#[no_mangle]
pub unsafe extern "C" fn cnc_vector_td_byte(object: *mut BooleanVector, index: u32) -> u8 {
    (*object).byte(index)
}

#[test]
fn the_crate_is_wired() {
    let mut vector = BooleanVector::new(9);
    assert_eq!(vector.length(), 9);
    assert_eq!(vector.array_len(), 2);
    vector.set(3, true);
    assert!(vector.is_true(3));
    assert_eq!(vector.first_true(), 3);
    assert_eq!(vector.first_false(), 0);
}
