//! `lzo1x_1_compress` from the LZO real-time compression library, as shipped
//! in `REDALERT/LZO1X_C.CPP` (348 lines; measured 203 own live lines under
//! shipped defines, no `*Class` set).
//!
//! The original `do_compress` jumps forward across branches (`goto match`,
//! `goto code_match`, `goto m3_m4_len`, `goto m3_m4_offset`), so the
//! extraction is restructured as an explicit state machine before
//! translation -- every state named for the original label it replaces. The
//! differential harness (`cpp/harness/lzo1x_c_diff.cpp`) runs the *original*
//! goto-based vendor source as its reference and checks the compressed
//! stream byte for byte. See `docs/hybrid-migration.md`, "the lzo family".
//!
//! The dictionary is the caller's `wrkmem`, `LZO1X_MEM_COMPRESS` bytes of
//! `void *` slots; the safe wrapper owns one for the caller.
//!
//! Note: `rust/cnc_lzo1xc` is the earlier shipped translation of this same
//! unit under its historical crate name; this crate is the `cnc_lzo1x_c`
//! scaffold named by the wave assignment, with its own `cnc_lzo1x_c_*` ABI.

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
    use crate::postfix::*;
    include!("generated.rs");
}

/// `LZO1X_MEM_COMPRESS`: the dictionary size in bytes.
pub const MEM_COMPRESS: usize = 16384 * std::mem::size_of::<*const u8>();

/// `LZO_E_OK`.
pub const LZO_E_OK: i32 = 0;
/// `LZO_E_ERROR`.
pub const LZO_E_ERROR: i32 = -1;
/// `LZO_E_INPUT_OVERRUN`: the safe wrapper's bound.
pub const LZO_E_INPUT_OVERRUN: i32 = -4;

/// A zeroed compression dictionary, sized for `lzo1x_1_compress`.
pub fn new_dict() -> Vec<u8> {
    vec![0u8; MEM_COMPRESS]
}

/// `lzo1x_1_compress(in, in_len, out, out_len, wrkmem)`.
///
/// `out` must have room for the worst case, `in.len() + in.len() / 16 + 64`
/// bytes is always enough for LZO1X-1.
///
/// # Safety
/// `dict` must be `MEM_COMPRESS` bytes.
pub unsafe fn compress(input: &[u8], out: &mut [u8], dict: &mut [u8]) -> (i32, usize) {
    debug_assert!(dict.len() >= MEM_COMPRESS);
    let mut out_len: u32 = 0;
    let rc = generated::lzo1x_1_compress_2(
        input.as_ptr(),
        input.len() as u32,
        out.as_mut_ptr(),
        &mut out_len,
        dict.as_mut_ptr() as *mut std::ffi::c_void,
    );
    (rc, out_len as usize)
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// `lzo1x_1_compress(in, in_len, out, out_len, wrkmem)`.
///
/// # Safety
/// `in_` readable for `in_len` bytes; `out` writable; `out_len` valid;
/// `wrkmem` writable for `MEM_COMPRESS` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_lzo1x_c_compress(
    in_: *const u8,
    in_len: u32,
    out: *mut u8,
    out_len: *mut u32,
    wrkmem: *mut std::ffi::c_void,
) -> i32 {
    generated::lzo1x_1_compress_2(in_, in_len, out, out_len, wrkmem)
}
