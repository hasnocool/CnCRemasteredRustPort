//! `Buffer` from `REDALERT/BUFF.CPP` / `BUFF.H`.
//!
//! The smallest class in the stream layer, and the one the whole layer allocates
//! through: `BufferStraw`, `BufferPipe`, `CacheStraw` and `INIClass`'s uu-block
//! helpers all hold a `Buffer` for their staging memory. It is a pointer, a
//! size, and an ownership flag -- no inheritance, no virtuals, no bitfields.
//!
//! The class has one dangerous corner, and the translation has to handle it
//! deliberately: the self-allocating constructor does `new char[size]`, and the
//! copy assignment and `Reset` do `delete[]`. cpp2rust lowers the constructor as
//! a Rust allocation and the frees as libc-sized ones, which do not match.
//! `tools/patch_buff_output.py` spells both frees as the allocation they undo.

use std::ffi::c_void;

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
    include!("generated.rs");

    impl Drop for Buffer {
        fn drop(&mut self) {
            // `~Buffer` is `Reset()`, and cpp2rust lowers the destructor as a
            // trait the normaliser strips -- so the destructor is re-emitted
            // here, over the same `Reset` the original calls.
            unsafe { Buffer::Reset(self) }
        }
    }
}

/// A byte buffer: a pointer, its size in bytes, and whether the object owns it.
///
/// The ownership flag is the class's own: a `Buffer` constructed over memory it
/// does not own leaves that memory alone on destruction, and one it allocated
/// releases it. `Default::default` is the empty buffer, the way
/// `Buffer(void * ptr=0, long size=0)` builds it.
pub struct Buffer {
    raw: generated::Buffer,
}

impl Default for Buffer {
    fn default() -> Self {
        Self::new()
    }
}

impl Buffer {
    /// An empty buffer (`Buffer()`).
    pub fn new() -> Self {
        let mut raw: generated::Buffer = unsafe { std::mem::zeroed() };
        unsafe { generated::Buffer::construct_3(&mut raw, std::ptr::null_mut(), 0) };
        Self { raw }
    }

    /// A buffer over memory the object does **not** own (`Buffer(void *, long)`).
    ///
    /// The memory is untouched when the `Buffer` is dropped.
    ///
    /// # Safety
    /// `ptr` must be valid for `size` bytes for as long as the buffer lives, or
    /// null.
    pub unsafe fn borrowed(ptr: *mut c_void, size: i64) -> Self {
        let mut raw: generated::Buffer = unsafe { std::mem::zeroed() };
        unsafe { generated::Buffer::construct_3(&mut raw, ptr, size) };
        Self { raw }
    }

    /// A buffer that allocates its own memory (`Buffer(long)`).
    ///
    /// A size of zero yields an empty buffer, exactly as the original does: the
    /// constructor only allocates when `size > 0`.
    pub fn allocated(size: i64) -> Self {
        let mut raw: generated::Buffer = unsafe { std::mem::zeroed() };
        unsafe { generated::Buffer::construct_1(&mut raw, size) };
        Self { raw }
    }

    /// A copy (`Buffer(Buffer const &)`).
    ///
    /// The copy does **not** own the memory either -- the original's copy
    /// constructor shares the pointer and leaves `IsAllocated` false, so
    /// dropping the copy never releases the original's memory. That is the
    /// behaviour being reproduced, not a copy of the data.
    pub fn copied(other: &Buffer) -> Self {
        let mut raw: generated::Buffer = unsafe { std::mem::zeroed() };
        unsafe {
            let ptr = generated::Buffer::Get_Buffer(&other.raw);
            let size = generated::Buffer::Get_Size(&other.raw);
            generated::Buffer::construct_3(&mut raw, ptr, size);
        }
        Self { raw }
    }

    /// `Reset`: release owned memory and return to the empty state.
    pub fn reset(&mut self) {
        unsafe { generated::Buffer::Reset(&mut self.raw) }
    }

    /// `Get_Buffer`: the pointer, null when the buffer is empty.
    pub fn as_ptr(&self) -> *mut c_void {
        unsafe { generated::Buffer::Get_Buffer(&self.raw) }
    }

    /// `Get_Buffer` as a byte slice, for code that wants to read what is there.
    pub fn as_bytes(&self) -> &[u8] {
        if self.as_ptr().is_null() {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.as_ptr().cast::<u8>(), self.size() as usize) }
    }

    /// `Get_Buffer` as a mutable byte slice.
    ///
    /// # Safety
    /// The buffer must not be aliased while the slice lives.
    pub unsafe fn as_bytes_mut(&mut self) -> &mut [u8] {
        if self.as_ptr().is_null() {
            return &mut [];
        }
        unsafe { std::slice::from_raw_parts_mut(self.as_ptr().cast::<u8>(), self.size() as usize) }
    }

    /// `Get_Size`: the size in bytes.
    pub fn size(&self) -> i64 {
        unsafe { generated::Buffer::Get_Size(&self.raw) }
    }

    /// `Is_Valid`: whether the pointer is non-null. A buffer can be valid with a
    /// size of zero, which is what the original's warning is about.
    pub fn is_valid(&self) -> bool {
        unsafe { generated::Buffer::Is_Valid(&self.raw) }
    }

    /// `operator =`: adopt another buffer's pointer and size.
    ///
    /// The assignment releases this buffer's memory when it owns it, and takes
    /// the other's pointer as borrowed -- the original's assignment does not
    /// copy and does not transfer ownership.
    pub fn assign(&mut self, other: &Buffer) -> &mut Self {
        unsafe {
            let ptr = generated::Buffer::to_pmutlibcc_void(&other.raw);
            generated::Buffer::copy_assign(&mut self.raw, &other.raw);
            let _ = ptr;
        }
        self
    }

    /// The raw struct, for the C ABI and for code that needs the C++ ABI.
    pub fn raw(&self) -> &generated::Buffer {
        &self.raw
    }

    /// The raw struct, mutably.
    pub fn raw_mut(&mut self) -> &mut generated::Buffer {
        &mut self.raw
    }

    /// `operator =` with the same buffer on both sides, which the original does
    /// **not** treat as a no-op: its `buffer != this` compares `BufferPtr`
    /// against the object's address, so the body runs and releases the buffer's
    /// own memory. Rust's borrow rules refuse `b.assign(&b)`, so the case is
    /// reachable through here -- and it is worth pinning, because a "fix" that
    /// compared contents instead would silently change the behaviour.
    pub fn assign_self(&mut self) {
        unsafe {
            let ptr: *mut generated::Buffer = &mut self.raw;
            let value: *const generated::Buffer = &self.raw;
            generated::Buffer::copy_assign(ptr, value);
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// An opaque handle to a `Buffer`.
#[repr(C)]
pub struct BufferHandle {
    buffer: Buffer,
}

/// # Safety
/// `ptr` must be valid for `size` bytes, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_buff_create_borrowed(
    ptr: *mut c_void,
    size: i64,
) -> *mut BufferHandle {
    Box::into_raw(Box::new(BufferHandle {
        buffer: Buffer::borrowed(ptr, size),
    }))
}

#[no_mangle]
pub extern "C" fn cnc_buff_create(size: i64) -> *mut BufferHandle {
    Box::into_raw(Box::new(BufferHandle {
        buffer: Buffer::allocated(size),
    }))
}

/// # Safety
/// `handle` must come from one of the create functions.
#[no_mangle]
pub unsafe extern "C" fn cnc_buff_destroy(handle: *mut BufferHandle) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_buff_reset(handle: *mut BufferHandle) {
    if let Some(h) = handle.as_mut() {
        h.buffer.reset();
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_buff_get_buffer(handle: *const BufferHandle) -> *mut c_void {
    match handle.as_ref() {
        Some(h) => h.buffer.as_ptr(),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_buff_get_size(handle: *const BufferHandle) -> i64 {
    match handle.as_ref() {
        Some(h) => h.buffer.size(),
        None => 0,
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_buff_is_valid(handle: *const BufferHandle) -> i32 {
    match handle.as_ref() {
        Some(h) => i32::from(h.buffer.is_valid()),
        None => 0,
    }
}

/// `operator =`: assign one handle's buffer to another.
///
/// # Safety
/// Both handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_buff_assign(dest: *mut BufferHandle, source: *const BufferHandle) {
    if let (Some(d), Some(s)) = (dest.as_mut(), source.as_ref()) {
        d.buffer.assign(&s.buffer);
    }
}

/// Fill the buffer with a pattern, so the harness can check the pointer is
/// really where the object says it is.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_buff_fill(handle: *mut BufferHandle, seed: u8) -> i32 {
    match handle.as_mut() {
        Some(h) => {
            let bytes = unsafe { h.buffer.as_bytes_mut() };
            for (i, b) in bytes.iter_mut().enumerate() {
                *b = seed.wrapping_add(i as u8);
            }
            bytes.len() as i32
        }
        None => 0,
    }
}

/// Read one byte out of the buffer, for the same check.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_buff_at(handle: *const BufferHandle, index: i32) -> i32 {
    match handle.as_ref() {
        Some(h) => {
            let bytes = h.buffer.as_bytes();
            if index < 0 || index as usize >= bytes.len() {
                return -1;
            }
            bytes[index as usize] as i32
        }
        None => -1,
    }
}
