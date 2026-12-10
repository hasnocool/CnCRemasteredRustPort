//! `Set_Shape_Buffer` and the two shape globals, from `REDALERT/SHAPE.CPP`.
//!
//! The file is the C++ replacement for the `SHAPE.ASM` module: it owns the
//! buffer the shape compressor builds its frames into and the setter that
//! installs it. There is no `shape.h` -- the declarations live in the `.cpp`
//! itself and the game core reaches the globals directly -- so this crate is
//! the whole module: two statics and one function.
//!
//! What the module *is* for: the game allocates one big scratch buffer
//! (`BigShapeBufferStart` / `TheaterShapeBufferStart` in `conquer.cpp`) and
//! points these globals at it, and every frame build afterwards writes into it.
//! A frame that does not fit is recompressed into a heap block instead, so the
//! size is a real limit rather than documentation.
//!
//! The `long` in `_ShapeBufferSize` is pinned to 32 bits by
//! `tools/prepare_shape.py`, because the original is Win32 code and cpp2rust
//! runs where `long` is 64.

use std::ffi::c_void;
use std::sync::atomic::Ordering;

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
}

/// Install the shape scratch buffer and its size.
///
/// `Set_Shape_Buffer` is what the game calls once, at startup, after it has
/// allocated the buffer; every frame build after that writes into it.
///
/// # Safety
/// `buffer` must be valid for `size` bytes for as long as it stays installed,
/// or null to take the buffer back out.
pub unsafe fn set_shape_buffer(buffer: *const c_void, size: i32) {
    unsafe {
        *generated::_ShapeBuffer_0_get_mut() = (buffer as *mut c_void).cast::<u8>();
        *generated::_ShapeBufferSize_1_get_mut() = size;
    }
}

/// The buffer currently installed, or null.
pub fn shape_buffer() -> *mut c_void {
    unsafe { *generated::_ShapeBuffer_0_get() as *mut c_void }
}

/// The size of the buffer currently installed.
pub fn shape_buffer_size() -> i32 {
    unsafe { *generated::_ShapeBufferSize_1_get() }
}

/// Whether a buffer is installed at all.
pub fn has_shape_buffer() -> bool {
    !shape_buffer().is_null()
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
//
// The statics are the reason this module exists, so the harness drives them
// through their own C names rather than through the Rust API: it installs a
// buffer on one side and reads it back on the other, which is exactly what
// `conquer.cpp` does.
// ---------------------------------------------------------------------------

/// The installed pointer, as a C ABI global, so the C++ side of the harness can
/// read what the Rust setter stored (and vice versa).
#[no_mangle]
pub static mut cnc_shape_buffer: *mut c_void = std::ptr::null_mut();
#[no_mangle]
pub static mut cnc_shape_buffer_size: i32 = 0;

/// The one atomic handle for the two statics: the harness installs a buffer on
/// one side and reads it back on the other through this.
#[no_mangle]
pub static cnc_shape_installs: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// `Set_Shape_Buffer`: install the buffer both in the Rust statics and in the
/// C-visible globals, so the two sides agree on what is installed.
///
/// # Safety
/// `buffer` must be valid for `size` bytes, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_shape_set_buffer(buffer: *mut c_void, size: i32) {
    unsafe {
        set_shape_buffer(buffer, size);
        cnc_shape_buffer = buffer;
        cnc_shape_buffer_size = size;
        cnc_shape_installs.fetch_add(1, Ordering::SeqCst);
    }
}

/// The pointer the Rust statics hold.
///
/// # Safety
/// None: reading a pointer is always sound.
#[no_mangle]
pub unsafe extern "C" fn cnc_shape_get_buffer() -> *mut c_void {
    shape_buffer()
}

/// The size the Rust statics hold.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_shape_get_size() -> i32 {
    shape_buffer_size()
}

/// How many times a buffer was installed.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_shape_install_count() -> u64 {
    cnc_shape_installs.load(Ordering::SeqCst)
}

/// Read one byte out of the installed buffer, so the harness can prove the
/// pointer really names the bytes the size claims.
///
/// # Safety
/// `index` must be inside the installed buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_shape_byte_at(index: i32) -> i32 {
    let buffer = shape_buffer();
    if buffer.is_null() || index < 0 || index >= shape_buffer_size() {
        return -1;
    }
    unsafe { *(buffer as *const u8).add(index as usize) as i32 }
}

/// Fill the installed buffer with a pattern, for the same proof.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_shape_fill(seed: u8) -> i32 {
    let buffer = shape_buffer();
    let size = shape_buffer_size();
    if buffer.is_null() || size <= 0 {
        return 0;
    }
    unsafe {
        for i in 0..size as usize {
            *(buffer as *mut u8).add(i) = seed.wrapping_add(i as u8);
        }
    }
    size
}
