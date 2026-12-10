//! `FixedHeapClass` / `FixedIHeapClass` / `TFixedIHeapClass` —
//! `REDALERT/HEAP.CPP`, translated.
//!
//! The fixed-block heap manager: one buffer split into `count` blocks of `Size`
//! bytes, a flag per block, and (for the indexed variants) a vector of the live
//! blocks. Measured: **213 own live lines**, class set
//! `['FixedHeapClass', 'FixedIHeapClass', 'TFixedIHeapClass', ...31 game
//! classes]`; the last group is the thirty-two explicit instantiations of the
//! save/load interface (`HEAP.CPP:63-113`).
//!
//! The shipped behaviour, read off the source:
//!
//! * the constructor (`HEAP.CPP:115-122`) stores the block size and zeroes the
//!   rest; the destructor (`:141-144`) is `Clear()`;
//! * `Set_Heap` (`:166-203`) clears the old heap, refuses a zero `Size`
//!   (`:177`), accepts a zero `count` as "disabled" (`:183`), resizes the flag
//!   vector, and allocates `count * Size` bytes **only when no buffer is
//!   given** (`:189-197`). Unlike the Tiberian Dawn twin, this revision does
//!   **not** zero the buffer: the bytes of a fresh heap are whatever the
//!   allocator returned. The allocation-failure branch keeps the shipped
//!   `FreeFlag.Clear()` and `return(false)`;
//! * `Allocate` (`:222-234`) takes the first false flag, marks it, counts it and
//!   returns block `index`; `Free` (`:253-268`) only accepts a pointer inside
//!   the heap whose flag is set, and `ID` (`:287-294`) is
//!   `(pointer - Buffer) / Size` or `-1`;
//! * `Clear` (`:312-326`) frees the buffer **only if this heap allocated it**,
//!   then zeroes the state; `Free_All` (`:343-348`) resets the count and the
//!   flags;
//! * the indexed variant's `Set_Heap` (`:417-426`) also resizes the active
//!   vector, `Allocate` (`:443-452`) appends the new block and zeroes its
//!   `Size` bytes, `Free` (`:473-479`) calls the base free, deletes the
//!   pointer from the vector and **returns false even on success** — the
//!   shipped quirk is kept — `Clear`/`Free_All` also clear the vector
//!   (`:381-402`), and `Logical_ID` (`:499-509`) is the block's position in
//!   the active vector, or `-1`;
//! * `TFixedIHeapClass` (`:527-669`) is the typed save/load interface:
//!   `Save` writes the active count, then each live block's heap index and
//!   `sizeof(T)` bytes; `Load` reads them back, marks the flag, counts the
//!   block, appends it to the active vector, fills it and constructs it in
//!   place with the `NoInitClass` tag; `Code_Pointers`/`Decode_Pointers` walk
//!   the live blocks. `Ptr`/`Raw_Ptr`/`Alloc`/`Free` are the typed accessors.
//!
//! The closure is `cpp/extracted/heap/heapstub.h`: the two vector classes the
//! heap drives (de-allocated to fixed bounds), the two save/load recorders
//! (`Pipe`/`Straw`), the `NoInitClass` tag, and the thirty-one game classes
//! flattened to one pinned opaque record width.
//!
//! `tools/patch_heap_output.py` repairs what the translator cannot see: the
//! base prefix `TFixedIHeapClass` lost, both derived constructors, the fourteen
//! base calls cpp2rust emitted as self-recursion, the dropped destructor, the
//! placement new in `Load`, the tag constructor's zeroing, and the
//! `delete[]`/`Vec` allocator mismatch in `Clear`.
//!
//! The C ABI is what `cpp/harness/heap_diff.cpp` drives on both sides;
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

/// `sizeof(T)` for every instantiated game class, pinned in
/// `cpp/extracted/heap/heapstub.h`.
pub const HEAP_RECORD_BYTES: usize = 16;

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
        unsafe { FixedHeapClass::ID(&*self.0, pointer) }
    }

    pub fn count(&self) -> i32 {
        unsafe { FixedHeapClass::Count(&*self.0) }
    }

    pub fn length(&self) -> i32 {
        unsafe { FixedHeapClass::Length(&*self.0) }
    }

    pub fn avail(&self) -> i32 {
        unsafe { FixedHeapClass::Avail(&*self.0) }
    }

    /// The block at `index` (`operator[]`, `HEAP.H:58-59`).
    pub fn block(&mut self, index: i32) -> *mut c_void {
        unsafe { FixedHeapClass::operator_index_12(&mut *self.0, index) }
    }
}

impl Drop for FixedHeap {
    fn drop(&mut self) {
        // `~FixedHeapClass` (`HEAP.CPP:141-144`): `Clear()`.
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
        unsafe { FixedIHeapClass::Active_Ptr_10(&mut *self.0, index) }
    }

    pub fn logical_id_ptr(&self, pointer: *const c_void) -> i32 {
        unsafe { FixedIHeapClass::Logical_ID_8(&*self.0, pointer) }
    }

    pub fn logical_id_index(&self, index: i32) -> i32 {
        unsafe { FixedIHeapClass::Logical_ID_9(&*self.0, index) }
    }

    pub fn id(&self, pointer: *const c_void) -> i32 {
        unsafe {
            FixedHeapClass::ID(
                &*(&*self.0 as *const FixedIHeapClass as *const FixedHeapClass),
                pointer,
            )
        }
    }

    pub fn count(&self) -> i32 {
        unsafe {
            FixedHeapClass::Count(&*self.0 as *const FixedIHeapClass as *const FixedHeapClass)
        }
    }

    pub fn length(&self) -> i32 {
        unsafe {
            FixedHeapClass::Length(&*self.0 as *const FixedIHeapClass as *const FixedHeapClass)
        }
    }

    pub fn avail(&self) -> i32 {
        unsafe {
            FixedHeapClass::Avail(&*self.0 as *const FixedIHeapClass as *const FixedHeapClass)
        }
    }
}

impl Drop for IndexedHeap {
    fn drop(&mut self) {
        // The shipped derived destructor is empty; the base one is `Clear()`.
        let base = (&mut *self.0) as *mut FixedIHeapClass as *mut FixedHeapClass;
        unsafe { FixedHeapClass::Clear(&mut *base) }
    }
}

pub struct RecordHeap(Box<TFixedIHeapClass>);

/// The flattened `FixedIHeapClass` prefix of `TFixedIHeapClass`.
fn record_base(this: &mut TFixedIHeapClass) -> &mut FixedIHeapClass {
    unsafe { &mut *((this as *mut TFixedIHeapClass) as *mut FixedIHeapClass) }
}

impl RecordHeap {
    /// `TFixedIHeapClass(void) : FixedIHeapClass(sizeof(T))`.
    pub fn new() -> Self {
        let mut storage: Box<TFixedIHeapClass> = unsafe { Box::new(std::mem::zeroed()) };
        unsafe { TFixedIHeapClass::construct(&raw mut *storage) };
        Self(storage)
    }

    pub fn set_heap(&mut self, count: i32, buffer: *mut c_void) -> bool {
        unsafe { FixedIHeapClass::Set_Heap(record_base(&mut *self.0), count, buffer) != 0 }
    }

    pub fn alloc(&mut self) -> *mut HeapRecord {
        unsafe { TFixedIHeapClass::Alloc(&mut *self.0) }
    }

    /// The typed `Free`; like the base, it returns false even on success.
    pub fn free(&mut self, pointer: *mut HeapRecord) -> i32 {
        unsafe { TFixedIHeapClass::Free_7(&mut *self.0, pointer) }
    }

    pub fn clear(&mut self) {
        unsafe { FixedIHeapClass::Clear(record_base(&mut *self.0)) }
    }

    pub fn free_all(&mut self) -> i32 {
        unsafe { FixedIHeapClass::Free_All(record_base(&mut *self.0)) }
    }

    pub fn ptr(&self, index: i32) -> *mut HeapRecord {
        unsafe { TFixedIHeapClass::Ptr(&*self.0, index) }
    }

    pub fn raw_ptr(&mut self, index: i32) -> *mut HeapRecord {
        unsafe { TFixedIHeapClass::Raw_Ptr(&mut *self.0, index) }
    }

    pub fn logical_id_ptr(&self, pointer: *const HeapRecord) -> i32 {
        unsafe { TFixedIHeapClass::Logical_ID_4(&*self.0, pointer) }
    }

    pub fn logical_id_index(&self, index: i32) -> i32 {
        unsafe { TFixedIHeapClass::Logical_ID_5(&*self.0, index) }
    }

    pub fn id(&self, pointer: *const HeapRecord) -> i32 {
        unsafe { TFixedIHeapClass::ID(&*self.0, pointer) }
    }

    pub fn count(&self) -> i32 {
        unsafe {
            FixedHeapClass::Count(&*self.0 as *const TFixedIHeapClass as *const FixedHeapClass)
        }
    }

    pub fn length(&self) -> i32 {
        unsafe {
            FixedHeapClass::Length(&*self.0 as *const TFixedIHeapClass as *const FixedHeapClass)
        }
    }

    pub fn avail(&self) -> i32 {
        unsafe {
            FixedHeapClass::Avail(&*self.0 as *const TFixedIHeapClass as *const FixedHeapClass)
        }
    }

    pub fn save(&self, pipe: &mut PipeRecorder) -> i32 {
        unsafe { TFixedIHeapClass::Save(&*self.0, &mut *pipe.0) }
    }

    pub fn load(&mut self, straw: &mut StrawRecorder) -> i32 {
        unsafe { TFixedIHeapClass::Load(&mut *self.0, &mut *straw.0) }
    }

    pub fn code_pointers(&mut self) {
        unsafe { TFixedIHeapClass::Code_Pointers(&mut *self.0) }
    }

    pub fn decode_pointers(&mut self) {
        unsafe { TFixedIHeapClass::Decode_Pointers(&mut *self.0) }
    }
}

impl Default for RecordHeap {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RecordHeap {
    fn drop(&mut self) {
        // The shipped derived destructors are empty; the base one is `Clear()`.
        unsafe { TFixedIHeapClass::destroy(&mut *self.0) }
    }
}

/// The save sink (`PIPE.H:63-92`, narrowed to `Put`).
pub struct PipeRecorder(Box<Pipe>);

impl PipeRecorder {
    pub fn new() -> Self {
        Self(unsafe { Box::new(std::mem::zeroed()) })
    }

    pub fn reset(&mut self) {
        unsafe { Pipe::Reset(&mut *self.0) }
    }

    pub fn length(&self) -> i32 {
        self.0.Length
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0.Buffer[..self.0.Length as usize]
    }
}

impl Default for PipeRecorder {
    fn default() -> Self {
        Self::new()
    }
}

/// The load source (`STRAW.H:61-84`, narrowed to `Get`).
pub struct StrawRecorder(Box<Straw>);

impl StrawRecorder {
    pub fn new() -> Self {
        Self(unsafe { Box::new(std::mem::zeroed()) })
    }

    pub fn fill(&mut self, bytes: &[u8]) {
        unsafe { Straw::Fill(&mut *self.0, bytes.as_ptr(), bytes.len() as i32) }
    }

    pub fn offset(&self) -> i32 {
        self.0.Offset
    }
}

impl Default for StrawRecorder {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI. The two sides' objects have different sizes (the closure vectors are
// bounded here), so the harness holds an opaque handle and reads state through
// the members below.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_new(size: i32) -> *mut FixedHeapClass {
    let mut storage: Box<FixedHeapClass> = Box::new(std::mem::zeroed());
    FixedHeapClass::construct(&raw mut *storage, size);
    Box::into_raw(storage)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_destroy(this: *mut FixedHeapClass) {
    FixedHeapClass::destroy(this);
    drop(Box::from_raw(this));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_set_heap(
    this: *mut FixedHeapClass,
    count: i32,
    buffer: *mut c_void,
) -> i32 {
    FixedHeapClass::Set_Heap(&mut *this, count, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_allocate(this: *mut FixedHeapClass) -> *mut c_void {
    FixedHeapClass::Allocate(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_free(
    this: *mut FixedHeapClass,
    pointer: *mut c_void,
) -> i32 {
    FixedHeapClass::Free(&mut *this, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_clear(this: *mut FixedHeapClass) {
    FixedHeapClass::Clear(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_free_all(this: *mut FixedHeapClass) -> i32 {
    FixedHeapClass::Free_All(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_id(
    this: *mut FixedHeapClass,
    pointer: *const c_void,
) -> i32 {
    FixedHeapClass::ID(&*this, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_block(
    this: *mut FixedHeapClass,
    index: i32,
) -> *mut c_void {
    FixedHeapClass::operator_index_12(&mut *this, index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_count(this: *mut FixedHeapClass) -> i32 {
    FixedHeapClass::Count(this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_length(this: *mut FixedHeapClass) -> i32 {
    FixedHeapClass::Length(this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_fixed_avail(this: *mut FixedHeapClass) -> i32 {
    FixedHeapClass::Avail(this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_new(size: i32) -> *mut FixedIHeapClass {
    let mut storage: Box<FixedIHeapClass> = Box::new(std::mem::zeroed());
    FixedIHeapClass::construct(&raw mut *storage, size);
    Box::into_raw(storage)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_destroy(this: *mut FixedIHeapClass) {
    FixedHeapClass::Clear(&mut *(this as *mut FixedHeapClass));
    drop(Box::from_raw(this));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_set_heap(
    this: *mut FixedIHeapClass,
    count: i32,
    buffer: *mut c_void,
) -> i32 {
    FixedIHeapClass::Set_Heap(&mut *this, count, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_allocate(this: *mut FixedIHeapClass) -> *mut c_void {
    FixedIHeapClass::Allocate(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_free(
    this: *mut FixedIHeapClass,
    pointer: *mut c_void,
) -> i32 {
    FixedIHeapClass::Free(&mut *this, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_clear(this: *mut FixedIHeapClass) {
    FixedIHeapClass::Clear(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_free_all(this: *mut FixedIHeapClass) -> i32 {
    FixedIHeapClass::Free_All(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_active_ptr(
    this: *mut FixedIHeapClass,
    index: i32,
) -> *mut c_void {
    FixedIHeapClass::Active_Ptr_10(&mut *this, index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_logical_id_ptr(
    this: *mut FixedIHeapClass,
    pointer: *const c_void,
) -> i32 {
    FixedIHeapClass::Logical_ID_8(&*this, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_logical_id_index(
    this: *mut FixedIHeapClass,
    index: i32,
) -> i32 {
    FixedIHeapClass::Logical_ID_9(&*this, index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_id(
    this: *mut FixedIHeapClass,
    pointer: *const c_void,
) -> i32 {
    FixedHeapClass::ID(&*(this as *const FixedHeapClass), pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_count(this: *mut FixedIHeapClass) -> i32 {
    FixedHeapClass::Count(this as *mut FixedHeapClass as *const FixedHeapClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_length(this: *mut FixedIHeapClass) -> i32 {
    FixedHeapClass::Length(this as *mut FixedHeapClass as *const FixedHeapClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_indexed_avail(this: *mut FixedIHeapClass) -> i32 {
    FixedHeapClass::Avail(this as *mut FixedHeapClass as *const FixedHeapClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_size() -> i32 {
    std::mem::size_of::<HeapRecord>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_new() -> *mut TFixedIHeapClass {
    let mut storage: Box<TFixedIHeapClass> = Box::new(std::mem::zeroed());
    TFixedIHeapClass::construct(&raw mut *storage);
    Box::into_raw(storage)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_destroy(this: *mut TFixedIHeapClass) {
    TFixedIHeapClass::destroy(this);
    drop(Box::from_raw(this));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_set_heap(
    this: *mut TFixedIHeapClass,
    count: i32,
    buffer: *mut c_void,
) -> i32 {
    FixedIHeapClass::Set_Heap(record_base(&mut *this), count, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_alloc(this: *mut TFixedIHeapClass) -> *mut HeapRecord {
    TFixedIHeapClass::Alloc(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_free(
    this: *mut TFixedIHeapClass,
    pointer: *mut HeapRecord,
) -> i32 {
    TFixedIHeapClass::Free_7(&mut *this, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_clear(this: *mut TFixedIHeapClass) {
    FixedIHeapClass::Clear(record_base(&mut *this))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_free_all(this: *mut TFixedIHeapClass) -> i32 {
    FixedIHeapClass::Free_All(record_base(&mut *this))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_ptr(
    this: *mut TFixedIHeapClass,
    index: i32,
) -> *mut HeapRecord {
    TFixedIHeapClass::Ptr(&*this, index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_raw_ptr(
    this: *mut TFixedIHeapClass,
    index: i32,
) -> *mut HeapRecord {
    TFixedIHeapClass::Raw_Ptr(&mut *this, index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_logical_id_ptr(
    this: *mut TFixedIHeapClass,
    pointer: *const HeapRecord,
) -> i32 {
    TFixedIHeapClass::Logical_ID_4(&*this, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_logical_id_index(
    this: *mut TFixedIHeapClass,
    index: i32,
) -> i32 {
    TFixedIHeapClass::Logical_ID_5(&*this, index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_id(
    this: *mut TFixedIHeapClass,
    pointer: *const HeapRecord,
) -> i32 {
    TFixedIHeapClass::ID(&*this, pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_save(this: *mut TFixedIHeapClass, pipe: *mut Pipe) -> i32 {
    TFixedIHeapClass::Save(&*this, pipe)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_load(
    this: *mut TFixedIHeapClass,
    straw: *mut Straw,
) -> i32 {
    TFixedIHeapClass::Load(&mut *this, straw)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_code_pointers(this: *mut TFixedIHeapClass) {
    TFixedIHeapClass::Code_Pointers(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_decode_pointers(this: *mut TFixedIHeapClass) {
    TFixedIHeapClass::Decode_Pointers(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_count(this: *mut TFixedIHeapClass) -> i32 {
    FixedHeapClass::Count(this as *mut FixedHeapClass as *const FixedHeapClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_length(this: *mut TFixedIHeapClass) -> i32 {
    FixedHeapClass::Length(this as *mut FixedHeapClass as *const FixedHeapClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_avail(this: *mut TFixedIHeapClass) -> i32 {
    FixedHeapClass::Avail(this as *mut FixedHeapClass as *const FixedHeapClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_fill(block: *mut HeapRecord, value: i32, count: i32) {
    std::ptr::write_bytes(block as *mut u8, value as u8, count as usize)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_record_byte(block: *const HeapRecord, offset: i32) -> i32 {
    *((block as *const u8).offset(offset as isize)) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_pipe_new() -> *mut Pipe {
    Box::into_raw(Box::new(std::mem::zeroed()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_pipe_destroy(this: *mut Pipe) {
    drop(Box::from_raw(this));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_pipe_reset(this: *mut Pipe) {
    Pipe::Reset(&mut *this)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_pipe_length(this: *mut Pipe) -> i32 {
    (*this).Length
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_pipe_bytes(this: *mut Pipe) -> *const u8 {
    (*this).Buffer.as_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_straw_new() -> *mut Straw {
    Box::into_raw(Box::new(std::mem::zeroed()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_straw_destroy(this: *mut Straw) {
    drop(Box::from_raw(this));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_straw_fill(this: *mut Straw, source: *const u8, length: i32) {
    Straw::Fill(&mut *this, source, length)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_heap_straw_offset(this: *mut Straw) -> i32 {
    (*this).Offset
}

#[test]
fn the_crate_is_wired() {
    let heap = FixedHeap::new(16);
    assert_eq!((heap.length(), heap.count(), heap.avail()), (0, 0, 0));
    assert_eq!(std::mem::size_of::<HeapRecord>(), HEAP_RECORD_BYTES);
}
