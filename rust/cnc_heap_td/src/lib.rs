//! `FixedHeapClass` / `FixedIHeapClass` — `TIBERIANDAWN/HEAP.CPP`, translated.
//!
//! The fixed-block heap manager: one buffer split into `count` blocks of `Size`
//! bytes, a flag per block, and (for the indexed variant) a vector of the live
//! blocks. Measured: **118 own live lines**, class set
//! `['FixedHeapClass', 'FixedIHeapClass']`.
//!
//! The shipped behaviour, read off the source:
//!
//! * the constructor (`HEAP.CPP:77-84`) stores the block size and zeroes the
//!   rest; the destructor (`:102-105`) is `Clear()`;
//! * `Set_Heap` (`:128-168`) clears the old heap, refuses a zero `Size`
//!   (`:139`), accepts a zero `count` as "disabled" (`:145`), resizes the flag
//!   vector, allocates `count * Size` bytes **only when no buffer is given**
//!   (`:151-159`), then `memset`s the whole buffer to zero (`:163`). The
//!   allocation-failure branch keeps the shipped `FreeFlag.Clear()` and
//!   `return(false)`;
//! * `Allocate` (`:187-199`) takes the first false flag, marks it, counts it and
//!   returns block `index`; `Free` (`:218-233`) only accepts a pointer inside
//!   the heap whose flag is set, and `ID` (`:253-259`) is
//!   `(pointer - Buffer) / Size` or `-1`;
//! * `Clear` (`:278-291`) frees the buffer **only if this heap allocated it**,
//!   then zeroes the state; `Free_All` (`:309-314`) resets the count and the
//!   flags;
//! * the indexed variant's `Set_Heap` (`:349-357`) also resizes the active
//!   vector, `Allocate` (`:360-368`) appends the new block and zeroes its
//!   `Size` bytes, `Free` (`:387-393`) calls the base free, deletes the
//!   pointer from the vector and **returns false even on success** — the
//!   shipped quirk is kept — and `Clear`/`Free_All` also clear the vector
//!   (`:335-346`).
//!
//! The closure is `cpp/extracted/heap_td/heapstub.h`: the two vector classes the
//! heap drives, de-allocated to fixed bounds. `BooleanVectorClass` keeps the
//! shipped `Resize`/`Clear`/`Reset`/`First_False`/`operator[]` over a plain
//! `bool` array (the shipped bit packing is an internal detail of those five
//! operations); `DynamicVectorClass<void *>` keeps the shipped `Add`,
//! `Delete(value)` (find, then shift the tail down), `Delete(index)`,
//! `Delete_All`, `Resize` and `operator[]`.
//!
//! `tools/patch_heap_td_output.py` repairs what the translator cannot see: the
//! derived constructor's base initialiser, the five base calls cpp2rust emitted
//! as self-recursion, the dropped destructor, and the `delete[]`/`Vec`
//! allocator mismatch in `Clear`.
//!
//! The C ABI is what `cpp/harness/heap_td_diff.cpp` drives on both sides;
//! `tests/parity.rs` pins the shipped values and quirks.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

use std::ffi::c_void;

// ---------------------------------------------------------------------------
// Owning wrappers. The generated classes are raw-pointer API; these own the
// storage and run the shipped destructor (`Clear`) exactly once.
// ---------------------------------------------------------------------------

pub struct FixedHeap(Box<FixedHeapClass>);

impl FixedHeap {
    /// `FixedHeapClass::FixedHeapClass(int size)`.
    pub fn new(size: i32) -> Self {
        let mut storage: Box<FixedHeapClass> = unsafe { Box::new(std::mem::zeroed()) };
        unsafe { FixedHeapClass::construct(&raw mut *storage, size) };
        Self(storage)
    }

    /// `FixedHeapClass::Set_Heap`. A null `buffer` lets the heap allocate.
    pub fn set_heap(&mut self, count: i32, buffer: *mut c_void) -> bool {
        unsafe { FixedHeapClass::Set_Heap(&mut *self.0, count, buffer) != 0 }
    }

    pub fn allocate(&mut self) -> *mut c_void {
        unsafe { FixedHeapClass::Allocate(&mut *self.0) }
    }

    pub fn free(&mut self, pointer: *mut c_void) -> bool {
        unsafe { FixedHeapClass::Free(&mut *self.0, pointer) != 0 }
    }

    pub fn clear(&mut self) {
        unsafe { FixedHeapClass::Clear(&mut *self.0) }
    }

    pub fn free_all(&mut self) -> bool {
        unsafe { FixedHeapClass::Free_All(&mut *self.0) != 0 }
    }

    pub fn id(&self, pointer: *const c_void) -> i32 {
        unsafe {
            FixedHeapClass::ID(
                (&*self.0) as *const FixedHeapClass as *mut FixedHeapClass,
                pointer,
            )
        }
    }

    pub fn count(&self) -> i32 {
        unsafe { FixedHeapClass::Count((&*self.0) as *const FixedHeapClass as *mut FixedHeapClass) }
    }

    pub fn length(&self) -> i32 {
        unsafe {
            FixedHeapClass::Length((&*self.0) as *const FixedHeapClass as *mut FixedHeapClass)
        }
    }

    pub fn avail(&self) -> i32 {
        unsafe { FixedHeapClass::Avail((&*self.0) as *const FixedHeapClass as *mut FixedHeapClass) }
    }
}

impl Drop for FixedHeap {
    fn drop(&mut self) {
        // `~FixedHeapClass` (`HEAP.CPP:102-105`): `Clear()`.
        unsafe { FixedHeapClass::Clear(&mut *self.0) }
    }
}

pub struct IndexedHeap(Box<FixedIHeapClass>);

impl IndexedHeap {
    /// `FixedIHeapClass::FixedIHeapClass(int size)`.
    pub fn new(size: i32) -> Self {
        let mut storage: Box<FixedIHeapClass> = unsafe { Box::new(std::mem::zeroed()) };
        unsafe { FixedIHeapClass::construct(&raw mut *storage, size) };
        Self(storage)
    }

    pub fn set_heap(&mut self, count: i32, buffer: *mut c_void) -> bool {
        unsafe { FixedIHeapClass::Set_Heap(&mut *self.0, count, buffer) != 0 }
    }

    pub fn allocate(&mut self) -> *mut c_void {
        unsafe { FixedIHeapClass::Allocate(&mut *self.0) }
    }

    /// The shipped `FixedIHeapClass::Free` returns false even when it frees.
    pub fn free(&mut self, pointer: *mut c_void) -> bool {
        unsafe { FixedIHeapClass::Free(&mut *self.0, pointer) != 0 }
    }

    pub fn clear(&mut self) {
        unsafe { FixedIHeapClass::Clear(&mut *self.0) }
    }

    pub fn free_all(&mut self) -> bool {
        unsafe { FixedIHeapClass::Free_All(&mut *self.0) != 0 }
    }

    pub fn active_ptr(&mut self, index: i32) -> *mut c_void {
        unsafe { FixedIHeapClass::Active_Ptr(&mut *self.0, index) }
    }

    pub fn id(&self, pointer: *const c_void) -> i32 {
        unsafe {
            FixedHeapClass::ID(
                (&*self.0) as *const FixedIHeapClass as *mut FixedHeapClass,
                pointer,
            )
        }
    }

    pub fn count(&self) -> i32 {
        unsafe {
            FixedHeapClass::Count((&*self.0) as *const FixedIHeapClass as *mut FixedHeapClass)
        }
    }

    pub fn length(&self) -> i32 {
        unsafe {
            FixedHeapClass::Length((&*self.0) as *const FixedIHeapClass as *mut FixedHeapClass)
        }
    }

    pub fn avail(&self) -> i32 {
        unsafe {
            FixedHeapClass::Avail((&*self.0) as *const FixedIHeapClass as *mut FixedHeapClass)
        }
    }
}

impl Drop for IndexedHeap {
    fn drop(&mut self) {
        // `~FixedIHeapClass` is empty; the base destructor (`HEAP.CPP:102-105`)
        // runs `Clear()`.
        let base = (&mut *self.0) as *mut FixedIHeapClass as *mut FixedHeapClass;
        unsafe { FixedHeapClass::Clear(&mut *base) }
    }
}

// ---------------------------------------------------------------------------
// C ABI. The two sides' objects have different sizes (the closure vectors are
// bounded here), so the harness holds an opaque handle and reads state through
// the members below.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_new(size: i32) -> *mut FixedHeapClass {
    let mut storage: Box<FixedHeapClass> = Box::new(std::mem::zeroed());
    FixedHeapClass::construct(&raw mut *storage, size);
    Box::into_raw(storage)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_destroy(this: *mut FixedHeapClass) {
    FixedHeapClass::destroy(this);
    drop(Box::from_raw(this));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_set_heap(
    this: *mut FixedHeapClass,
    count: i32,
    buffer: *mut c_void,
) -> i32 {
    FixedHeapClass::Set_Heap(&mut *this, count, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_allocate(this: *mut FixedHeapClass) -> *mut c_void {
    FixedHeapClass::Allocate(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_free(
    this: *mut FixedHeapClass,
    pointer: *mut c_void,
) -> i32 {
    FixedHeapClass::Free(&mut *this, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_clear(this: *mut FixedHeapClass) {
    FixedHeapClass::Clear(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_free_all(this: *mut FixedHeapClass) -> i32 {
    FixedHeapClass::Free_All(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_id(
    this: *mut FixedHeapClass,
    pointer: *const c_void,
) -> i32 {
    FixedHeapClass::ID(this, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_count(this: *mut FixedHeapClass) -> i32 {
    FixedHeapClass::Count(this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_length(this: *mut FixedHeapClass) -> i32 {
    FixedHeapClass::Length(this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_fixed_avail(this: *mut FixedHeapClass) -> i32 {
    FixedHeapClass::Avail(this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_new(size: i32) -> *mut FixedIHeapClass {
    let mut storage: Box<FixedIHeapClass> = Box::new(std::mem::zeroed());
    FixedIHeapClass::construct(&raw mut *storage, size);
    Box::into_raw(storage)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_destroy(this: *mut FixedIHeapClass) {
    let base = this as *mut FixedHeapClass;
    FixedHeapClass::Clear(&mut *base);
    drop(Box::from_raw(this));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_set_heap(
    this: *mut FixedIHeapClass,
    count: i32,
    buffer: *mut c_void,
) -> i32 {
    FixedIHeapClass::Set_Heap(&mut *this, count, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_allocate(this: *mut FixedIHeapClass) -> *mut c_void {
    FixedIHeapClass::Allocate(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_free(
    this: *mut FixedIHeapClass,
    pointer: *mut c_void,
) -> i32 {
    FixedIHeapClass::Free(&mut *this, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_clear(this: *mut FixedIHeapClass) {
    FixedIHeapClass::Clear(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_free_all(this: *mut FixedIHeapClass) -> i32 {
    FixedIHeapClass::Free_All(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_active_ptr(
    this: *mut FixedIHeapClass,
    index: i32,
) -> *mut c_void {
    FixedIHeapClass::Active_Ptr(&mut *this, index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_id(
    this: *mut FixedIHeapClass,
    pointer: *const c_void,
) -> i32 {
    FixedHeapClass::ID(this as *mut FixedHeapClass, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_count(this: *mut FixedIHeapClass) -> i32 {
    FixedHeapClass::Count(this as *mut FixedHeapClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_length(this: *mut FixedIHeapClass) -> i32 {
    FixedHeapClass::Length(this as *mut FixedHeapClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_td_indexed_avail(this: *mut FixedIHeapClass) -> i32 {
    FixedHeapClass::Avail(this as *mut FixedHeapClass)
}

#[test]
fn the_crate_is_wired() {
    let heap = FixedHeap::new(16);
    assert_eq!((heap.length(), heap.count(), heap.avail()), (0, 0, 0));
}
