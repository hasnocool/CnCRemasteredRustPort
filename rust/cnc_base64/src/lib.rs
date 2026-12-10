//! Base64 codec extracted from `REDALERT/BASE64.CPP` and translated by cpp2rust.
//!
//! The C++ source is unchanged except for one pre-pass: its bitfield `SubCode`
//! union was replaced by explicit shifts of `packet.Raw`, because cpp2rust
//! silently mistranslates bitfields into full-width fields (which produced a
//! memory-unsafe translation, not a compile error). See `docs/hybrid-migration.md`.
//!
//! `generated.rs` is the cpp2rust output after `tools/normalize_cpp2rust.py`.
//! It is kept verbatim apart from that mechanical normalisation.

use std::ffi::c_void;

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

pub use generated::{Base64_Decode_6, Base64_Encode_5};

// ---------------------------------------------------------------------------
// C ABI (the hybrid boundary used by the C++ harness and, eventually, the game)
// ---------------------------------------------------------------------------

/// C ABI mirror of `Base64_Encode(void const *, int, void *, int)`.
///
/// # Safety
/// `source` must point to `slen` readable bytes and `dest` to `dlen` writable
/// bytes, exactly as required by the original C++ function.
#[no_mangle]
pub unsafe extern "C" fn cnc_base64_encode(
    source: *const c_void,
    slen: i32,
    dest: *mut c_void,
    dlen: i32,
) -> i32 {
    Base64_Encode_5(source, slen, dest, dlen)
}

/// C ABI mirror of `Base64_Decode(void const *, int, void *, int)`.
///
/// # Safety
/// Same contract as [`cnc_base64_encode`].
#[no_mangle]
pub unsafe extern "C" fn cnc_base64_decode(
    source: *const c_void,
    slen: i32,
    dest: *mut c_void,
    dlen: i32,
) -> i32 {
    Base64_Decode_6(source, slen, dest, dlen)
}

/// Encode `input` as standard Base64 (with `=` padding).
///
/// Matches `Base64_Encode` in `REDALERT/BASE64.CPP` exactly, including its
/// behaviour of returning an empty buffer for empty input.
pub fn encode(input: &[u8]) -> Vec<u8> {
    if input.is_empty() {
        return Vec::new();
    }
    // 4 output bytes per 3 input bytes, rounded up, plus the trailing NUL the
    // original writes when space allows.
    let cap = input.len().div_ceil(3) * 4 + 1;
    let mut out = vec![0u8; cap];
    let written = unsafe {
        Base64_Encode_5(
            input.as_ptr().cast(),
            input.len() as i32,
            out.as_mut_ptr().cast(),
            out.len() as i32,
        )
    };
    out.truncate(written as usize);
    out
}

/// Decode standard Base64 into raw bytes.
///
/// Invalid characters are skipped, matching `Base64_Decode` in the original.
pub fn decode(input: &[u8]) -> Vec<u8> {
    if input.is_empty() {
        return Vec::new();
    }
    let cap = input.len().div_ceil(4) * 3 + 3;
    let mut out = vec![0u8; cap];
    let written = unsafe {
        Base64_Decode_6(
            input.as_ptr().cast(),
            input.len() as i32,
            out.as_mut_ptr().cast(),
            out.len() as i32,
        )
    };
    out.truncate(written as usize);
    out
}
