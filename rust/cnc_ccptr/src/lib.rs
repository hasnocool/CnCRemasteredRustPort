//! `CCPtr<T>` from `REDALERT/CCPTR.CPP` — the save/load-safe smart pointer.
//!
//! The game stores object references as `ID` numbers so a save file needs no
//! pointer fixups. `CCPtr<T>` is the handle: it holds the `ID`, and resolves it
//! through the global `FixedIHeapClass` only when dereferenced. The translation
//! unit is a template with thirty-one explicit instantiations over the object
//! model, its static heap pointer, and two out-of-line member bodies:
//!
//! * `CCPtr<T>::CCPtr(T * ptr)` copies `ptr->ID` (or leaves `-1` for null);
//! * `CCPtr<T>::operator >` compares the two objects' `Name()` strings with
//!   `stricmp`, so the ordering is case-insensitive.
//!
//! The umbrella `function.h` is routed at `cpp/extracted/ccptr/ccptrstub.h`,
//! which flattens the thirty-one game classes to the only shape the unit
//! reaches: an `int ID`, a name buffer and `Name()`. The heap's `Length()` and
//! `operator[]` are the bound and the slot lookup every pointer accessor uses.
//!
//! Two facts about the shipped code are easy to get wrong and are pinned in
//! `tests/parity.rs` and in `cpp/harness/ccptr_diff.cpp`:
//!
//! * the constructor copies the **object's** `ID`, not the heap slot it was
//!   found in — `CCPtr(&objects[0])` is `7` when that object's `ID` is `7`;
//! * `operator >` is `stricmp`, so `"ALPHA"` and `"alpha"` are equal and
//!   neither is greater; it is not a byte comparison.
//!
//! `cpp2rust` has no template support (measured: translating the shipped file
//! exits with `ERROR: empty output file`), so `cpp/extracted/ccptr/
//! ccptr_translate.cpp` is the same class over one concrete object shape and
//! the two shipped bodies verbatim. The shipped template remains in `ccptr.h`
//! and is what the C++ side of the differential harness compiles.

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
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

use std::ffi::{c_char, c_void};
use std::sync::Mutex;

/// Serialises the heap install and the handle operations. `CCPtr<T>::Heap` is a
/// process-wide static in the shipped class; the harness and the tests must not
/// interleave two heaps through it.
static HEAP_LOCK: Mutex<()> = Mutex::new(());

fn lock() -> std::sync::MutexGuard<'static, ()> {
    HEAP_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// One `FixedIHeapClass` plus the object storage its slots point into.
///
/// The C++ side of the harness keeps the same table; `push` returns the slot
/// index so the two sides can be filled with the same sequence.
pub struct Heap {
    raw: *mut generated::FixedIHeapClass,
    objects: Vec<*mut generated::CCPtrObject>,
}

impl Heap {
    /// An empty heap: no slots, `Length()` zero.
    pub fn new() -> Self {
        // `FixedIHeapClass`'s fields are the stub's `Slots[64]` and `Count`;
        // all-zero is exactly the stub's constructor (`Count = 0`, null slots).
        let raw = Box::into_raw(Box::new(unsafe {
            std::mem::zeroed::<generated::FixedIHeapClass>()
        }));
        Heap {
            raw,
            objects: Vec::new(),
        }
    }

    /// Add one object at the next slot and return that slot index.
    ///
    /// `id` is the handle the object carries (`ID`); the slot index is where
    /// the heap finds it. The shipped object model keeps them equal; the
    /// translator's constructor test deliberately does not.
    pub fn push(&mut self, id: i32, name: &[u8]) -> usize {
        assert!(name.len() < 64, "the stub name buffer is 64 bytes");
        let mut object = unsafe { std::mem::zeroed::<generated::CCPtrObject>() };
        object.ID = id;
        for (index, byte) in name.iter().enumerate() {
            object.NameBuf[index] = *byte as c_char;
        }
        let pointer = Box::into_raw(Box::new(object));
        let slot = self.objects.len() as i32;
        self.objects.push(pointer);
        unsafe {
            generated::FixedIHeapClass::Set(self.raw, slot, pointer as *mut c_void);
        }
        slot as usize
    }

    /// Install this heap for the generated accessors. Callers hold the lock.
    fn install(&self) {
        unsafe { generated::CCPtr::Set_Heap(self.raw) };
    }

    /// `CCPtr<T>::CCPtr(T * ptr)`: the shipped constructor's answer, as the
    /// handle it stores. `None` is the null pointer, which answers `-1`.
    pub fn construct(&self, object: Option<usize>) -> i32 {
        let _guard = lock();
        self.install();
        let pointer = match object {
            Some(index) => self.objects[index],
            None => std::ptr::null_mut(),
        };
        let mut handle = generated::CCPtr::default();
        unsafe {
            generated::CCPtr::construct_2(&mut handle, pointer);
            generated::CCPtr::Raw(&handle)
        }
    }

    /// `CCPtr(void) : ID(-1)`: the shipped default constructor.
    pub fn default_handle(&self) -> i32 {
        let _guard = lock();
        self.install();
        let handle = generated::CCPtr::default();
        unsafe { generated::CCPtr::Raw(&handle) }
    }

    /// `Is_Valid()`: `ID != -1`.
    pub fn is_valid(&self, raw: i32) -> bool {
        let _guard = lock();
        self.install();
        let mut handle = generated::CCPtr::default();
        unsafe {
            generated::CCPtr::Set_Raw(&mut handle, raw);
            generated::CCPtr::Is_Valid(&handle)
        }
    }

    /// `Raw()`: the stored ID.
    pub fn raw(&self, raw: i32) -> i32 {
        let _guard = lock();
        self.install();
        let mut handle = generated::CCPtr::default();
        unsafe {
            generated::CCPtr::Set_Raw(&mut handle, raw);
            generated::CCPtr::Raw(&handle)
        }
    }

    /// `CCPtr<T>::operator >`: a case-insensitive `Name()` comparison.
    ///
    /// Both handles must resolve (`ID != -1` and `ID < Length()`), exactly as
    /// the shipped conversion asserts.
    pub fn greater(&self, lhs: i32, rhs: i32) -> bool {
        let _guard = lock();
        self.install();
        let mut left = generated::CCPtr::default();
        let mut right = generated::CCPtr::default();
        unsafe {
            generated::CCPtr::Set_Raw(&mut left, lhs);
            generated::CCPtr::Set_Raw(&mut right, rhs);
            generated::CCPtr::operator_gt(&left, &right)
        }
    }
}

impl Default for Heap {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Heap {
    fn drop(&mut self) {
        let _guard = lock();
        unsafe {
            generated::FixedIHeapClass::Reset(self.raw);
            for object in self.objects.drain(..) {
                drop(Box::from_raw(object));
            }
            drop(Box::from_raw(self.raw));
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_ccptr_heap_create() -> *mut Heap {
    Box::into_raw(Box::new(Heap::new()))
}

/// # Safety
/// `heap` must come from `cnc_ccptr_heap_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccptr_heap_destroy(heap: *mut Heap) {
    if !heap.is_null() {
        drop(Box::from_raw(heap));
    }
}

/// # Safety
/// `heap` must be a live pointer from `cnc_ccptr_heap_create`, and `name` must
/// be a NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccptr_heap_push(heap: *mut Heap, id: i32, name: *const c_char) -> i32 {
    if heap.is_null() || name.is_null() {
        return -1;
    }
    let bytes = std::ffi::CStr::from_ptr(name).to_bytes();
    (*heap).push(id, bytes) as i32
}

/// # Safety
/// `heap` must be a live pointer from `cnc_ccptr_heap_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccptr_construct(heap: *mut Heap, object_index: i32) -> i32 {
    if heap.is_null() {
        return -1;
    }
    let object = if object_index < 0 {
        None
    } else {
        Some(object_index as usize)
    };
    (*heap).construct(object)
}

/// The shipped `CCPtr(void)` handle: `-1`.
#[no_mangle]
pub extern "C" fn cnc_ccptr_default() -> i32 {
    let handle = generated::CCPtr::default();
    unsafe { generated::CCPtr::Raw(&handle) }
}

/// # Safety
/// `heap` must be a live pointer from `cnc_ccptr_heap_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccptr_is_valid(heap: *mut Heap, raw: i32) -> i32 {
    if heap.is_null() {
        return 0;
    }
    (*heap).is_valid(raw) as i32
}

/// # Safety
/// `heap` must be a live pointer from `cnc_ccptr_heap_create`, and both IDs
/// must resolve through it.
#[no_mangle]
pub unsafe extern "C" fn cnc_ccptr_greater(heap: *mut Heap, lhs: i32, rhs: i32) -> i32 {
    if heap.is_null() {
        return 0;
    }
    (*heap).greater(lhs, rhs) as i32
}
