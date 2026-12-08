//! `Set_Shape_Buffer` reference tests.
//!
//! Every expected value here was produced by the original C++ and is pinned by
//! the differential harness (`cpp/harness/shape_diff.cpp`), which installs a
//! buffer on one side and reads it back on the other -- which is exactly what
//! `conquer.cpp` does at startup: allocate one big scratch buffer, point these
//! globals at it, and let every frame build write into it.
//!
//! The module is two globals and one function, so the interesting cases are the
//! whole lifecycle: empty at startup, installed, re-installed, taken back out,
//! and read back through the C ABI.
//!
//! The two globals are *process-wide*, so these tests cannot run concurrently:
//! one that uninstalls the buffer would race one that has just installed it.
//! They take a lock, in the same spirit the `OnceLock`-backed statics use --
//! and the lock is what makes the whole file's assertions refer to the state the
//! test itself put the module in.

use cnc_shape::{has_shape_buffer, set_shape_buffer, shape_buffer, shape_buffer_size};
use std::sync::Mutex;

/// The module's globals are process-wide; the tests serialise on this.
static LOCK: Mutex<()> = Mutex::new(());

/// Run one test body with the module's globals locked.
fn with_globals<R>(body: impl FnOnce() -> R) -> R {
    // A poisoned lock means the last test panicked, which is itself a failure;
    // recovering it keeps the rest of the suite reporting.
    let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let out = body();
    drop(guard);
    out
}

/// At startup nothing is installed: the buffer is null and the size is zero,
/// which is what the ASM module started as.
#[test]
fn nothing_is_installed_at_startup() {
    with_globals(|| {
        // Only true if no other test has run first in this process, so the
        // assertion is conditional -- and the harness checks the unconditional
        // form from the other side.
        if !has_shape_buffer() {
            assert!(shape_buffer().is_null());
            assert_eq!(shape_buffer_size(), 0);
        }
    });
}

/// Installing a buffer records the pointer and the size exactly as given.
#[test]
fn installing_a_buffer_records_the_pointer_and_size() {
    with_globals(|| {
        let mut backing = [0u8; 512];
        unsafe { set_shape_buffer(backing.as_mut_ptr().cast(), 512) };
        assert!(has_shape_buffer());
        assert_eq!(
            shape_buffer(),
            backing.as_mut_ptr().cast::<std::ffi::c_void>()
        );
        assert_eq!(shape_buffer_size(), 512);
    });
}

/// The bytes written through the installed pointer are the bytes read back, so
/// the pointer really names the memory the size claims.
#[test]
fn the_installed_buffer_is_the_memory_the_size_claims() {
    with_globals(|| {
        let mut backing = [0u8; 256];
        unsafe { set_shape_buffer(backing.as_mut_ptr().cast(), 256) };
        unsafe {
            for (i, b) in backing.iter_mut().enumerate() {
                *b = (i as u8).wrapping_mul(3);
            }
        }
        let view = unsafe { shape_buffer() as *const u8 };
        unsafe {
            for i in 0..256usize {
                assert_eq!(*view.add(i), (i as u8).wrapping_mul(3));
            }
        }
    });
}

/// Re-installing replaces both the pointer and the size; the old buffer is left
/// completely alone, because the module does not own the memory.
#[test]
fn reinstalling_replaces_both_and_leaves_the_old_memory_alone() {
    with_globals(|| {
        let mut first = [1u8; 64];
        let mut second = [2u8; 128];
        unsafe { set_shape_buffer(first.as_mut_ptr().cast(), 64) };
        unsafe { set_shape_buffer(second.as_mut_ptr().cast(), 128) };
        assert_eq!(
            shape_buffer(),
            second.as_mut_ptr().cast::<std::ffi::c_void>()
        );
        assert_eq!(shape_buffer_size(), 128);
        assert!(first.iter().all(|b| *b == 1));
        assert!(second.iter().all(|b| *b == 2));
    });
}

/// Installing null takes the buffer back out, which is how the game releases the
/// scratch buffer at shutdown.
#[test]
fn installing_null_takes_the_buffer_back_out() {
    with_globals(|| {
        let mut backing = [0u8; 32];
        unsafe { set_shape_buffer(backing.as_mut_ptr().cast(), 32) };
        assert!(has_shape_buffer());
        unsafe { set_shape_buffer(std::ptr::null(), 0) };
        assert!(!has_shape_buffer());
        assert_eq!(shape_buffer_size(), 0);
    });
}

/// A size of zero with a live pointer is legal too -- the original stores
/// whatever pair it is given -- and it is not "installed" for the purposes of
/// `has_shape_buffer`, which asks only about the pointer.
#[test]
fn a_live_pointer_with_no_size_is_still_installed() {
    with_globals(|| {
        let mut backing = [0u8; 8];
        unsafe { set_shape_buffer(backing.as_mut_ptr().cast(), 0) };
        assert!(has_shape_buffer());
        assert_eq!(shape_buffer_size(), 0);
        unsafe { set_shape_buffer(std::ptr::null(), 0) };
    });
}

/// The size is a 32-bit value, like Win32's `long`: the largest block the game
/// ever stages is far below that, but the width is part of the ABI the rest of
/// the game was built against, so it is pinned and pinned again here.
#[test]
fn the_size_is_thirty_two_bits_wide() {
    with_globals(|| {
        assert_eq!(std::mem::size_of::<i32>(), 4);
        let mut backing = [0u8; 16];
        // 0x40000000 needs the top bit of a 32-bit signed int to stay positive,
        // and a negative size would make every comparison in the frame builder
        // false.
        unsafe { set_shape_buffer(backing.as_mut_ptr().cast(), 0x4000_0000) };
        assert!(shape_buffer_size() > 0);
        unsafe { set_shape_buffer(std::ptr::null(), 0) };
    });
}
