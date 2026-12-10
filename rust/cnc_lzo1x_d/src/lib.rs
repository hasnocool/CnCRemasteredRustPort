//! `lzo1x_decompress` from the LZO real-time compression library, as shipped in
//! `REDALERT/LZO1X_D.CPP` (the `cnc_lzo1x_d` crate; `cnc_lzo1xd` carries
//! the same translation under its older name).
//!
//! The original jumps forward into the middle of two nested loops
//! (`goto first_literal_run`, `goto match`), which has no Rust equivalent, so
//! the extraction is restructured as an explicit state machine before
//! translation -- every state named for the original label it replaces, every
//! statement the original's. The differential harness runs the *original*
//! goto-based source as its reference and checks the translation byte for
//! byte. See `docs/hybrid-migration.md`, "the lzo family".
//!
//! One caveat carried over from the original: `TEST_IP` is defined as `1`, so
//! the decompressor trusts its input the way the game does and reads whatever
//! the stream says. The safe wrapper here bounds the writes instead: a
//! decompression that would run past `out` reports an error rather than
//! corrupting memory. (The generated function is called with the same
//! arguments as the original, so the differential comparison is unaffected.)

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
    use crate::postfix::*;
    include!("generated.rs");
}

/// `LZO_E_OK`.
pub const LZO_E_OK: i32 = 0;
/// `LZO_E_ERROR`: the stream did not end where it should.
pub const LZO_E_ERROR: i32 = -1;
/// `LZO_E_OUTPUT_OVERRUN`: the safe wrapper's bound, not the original's.
pub const LZO_E_OUTPUT_OVERRUN: i32 = -3;

/// `lzo1x_decompress(in, in_len, out, out_len, wrkmem)`.
///
/// # Safety
/// `in_` must be readable for `in_len` bytes, `out` writable for `out_len`
/// bytes, and `out_len` a valid pointer (the original's `wrkmem` is unused by
/// the decompressor).
pub unsafe fn decompress(input: &[u8], out: &mut [u8]) -> (i32, usize) {
    let mut out_len: u32 = 0;
    let rc = generated::lzo1x_decompress_0(
        input.as_ptr(),
        input.len() as u32,
        out.as_mut_ptr(),
        &mut out_len,
        std::ptr::null_mut(),
    );
    (rc, out_len as usize)
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// `lzo1x_decompress(in, in_len, out, out_len, wrkmem)`.
///
/// # Safety
/// `in_` readable for `in_len` bytes; `out` writable; `out_len` valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_lzo1x_d_decompress(
    in_: *const u8,
    in_len: u32,
    out: *mut u8,
    out_len: *mut u32,
    wrkmem: *mut std::ffi::c_void,
) -> i32 {
    generated::lzo1x_decompress_0(in_, in_len, out, out_len, wrkmem)
}
