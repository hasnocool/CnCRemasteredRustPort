//! `Buffer` reference tests.
//!
//! Every expected value here was produced by the original C++ and is pinned by
//! the differential harness (`cpp/harness/buff_diff.cpp`), which drives both
//! implementations over the same buffers: the allocation, the size and pointer
//! accessors, the copy that borrows rather than owns, and the assignment that
//! releases what it owned.
//!
//! The class is a pointer, a size, and an ownership flag, so the interesting
//! behaviour is exactly the ownership transitions -- and the one hazard the
//! translation carries: the allocation and the free must agree, or the process
//! aborts in the allocator rather than failing a test.

use cnc_buff::Buffer;

/// An empty buffer is valid-by-pointer=false and has a zero size, and dropping
/// it releases nothing.
#[test]
fn the_default_buffer_is_empty() {
    let buffer = Buffer::new();
    assert!(!buffer.is_valid());
    assert_eq!(buffer.size(), 0);
    assert!(buffer.as_ptr().is_null());
    assert!(buffer.as_bytes().is_empty());
}

/// The self-allocating constructor allocates exactly `size` bytes, zeroed, and
/// `Reset` gives them back -- which is what proves the allocation and the free
/// agree (a mismatched pair aborts in the allocator, so a clean drop is the
/// assertion).
#[test]
fn an_allocated_buffer_owns_its_memory() {
    let buffer = Buffer::allocated(64);
    assert!(buffer.is_valid());
    assert_eq!(buffer.size(), 64);
    assert!(!buffer.as_ptr().is_null());
    assert!(buffer.as_bytes().iter().all(|b| *b == 0));
    let written = unsafe { buffer.as_bytes() };
    assert_eq!(written.len(), 64);
    drop(buffer);
}

/// A size of zero allocates nothing: the original only allocates when
/// `size > 0`, and the flag stays false so the destructor releases nothing.
#[test]
fn a_zero_sized_allocation_allocates_nothing() {
    let buffer = Buffer::allocated(0);
    assert!(!buffer.is_valid());
    assert_eq!(buffer.size(), 0);
}

/// A valid pointer with a zero size is legal: the object can be used for its
/// pointer, and anything that needs a size fails. That is the original's
/// documented case.
#[test]
fn a_pointer_with_no_size_is_valid() {
    let mut backing = [0u8; 16];
    let buffer = unsafe { Buffer::borrowed(backing.as_mut_ptr().cast(), 0) };
    assert!(buffer.is_valid());
    assert_eq!(buffer.size(), 0);
    assert!(buffer.as_bytes().is_empty());
}

/// `Reset` releases owned memory and returns to the empty state; a borrowed
/// buffer's memory is untouched, because the flag says the object does not own
/// it.
#[test]
fn reset_releases_owned_memory_and_leaves_borrowed_memory() {
    let mut backing = [7u8; 8];
    let mut borrowed = unsafe { Buffer::borrowed(backing.as_mut_ptr().cast(), 8) };
    borrowed.reset();
    assert!(!borrowed.is_valid());
    assert_eq!(backing, [7u8; 8]);

    let mut owned = Buffer::allocated(8);
    owned.reset();
    assert!(!owned.is_valid());
    assert_eq!(owned.size(), 0);
}

/// The copy constructor shares the pointer and does not take ownership, so
/// dropping the copy leaves the original's memory alone.
#[test]
fn a_copy_borrows_the_originals_memory() {
    let original = Buffer::allocated(32);
    let copy = Buffer::copied(&original);
    assert_eq!(copy.as_ptr(), original.as_ptr());
    assert_eq!(copy.size(), 32);
    drop(copy);
    assert_eq!(original.size(), 32);
    assert!(!original.as_ptr().is_null());
}

/// `operator =` releases what this buffer owned, then borrows the other's
/// pointer. Assigning a buffer to itself is a no-op, because the original
/// compares pointers rather than contents.
#[test]
fn assignment_releases_the_old_memory_and_borrows_the_new() {
    let mut target = Buffer::allocated(16);
    let source = Buffer::allocated(8);
    target.assign(&source);
    assert_eq!(target.as_ptr(), source.as_ptr());
    assert_eq!(target.size(), 8);

    // Self-assignment is a bug in the original, reproduced here. The original's
    // `if (buffer != this)` compares `BufferPtr` (through `operator void *`)
    // against the object's address -- never equal -- so the body runs and
    // releases the buffer's own memory, leaving the object pointing at freed
    // storage. The pointer, size and validity survive; the memory does not.
    // The harness reads the freed bytes to prove it; this test stops at the
    // pointer, because reading freed memory is undefined behaviour.
    let ptr = target.as_ptr();
    let size = target.size();
    target.assign_self();
    assert_eq!(target.as_ptr(), ptr);
    assert_eq!(target.size(), size);
    assert!(target.is_valid());
    assert_eq!(target.as_ptr(), ptr);
    assert_eq!(target.size(), size);
    drop(target);
}

/// The bytes written through the pointer are the bytes read back, at the
/// offsets the object says it owns.
#[test]
fn the_memory_is_readable_and_writable() {
    let mut buffer = Buffer::allocated(256);
    unsafe {
        let bytes = buffer.as_bytes_mut();
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = i as u8;
        }
    }
    for i in 0..256usize {
        assert_eq!(buffer.as_bytes()[i], i as u8);
    }
}
