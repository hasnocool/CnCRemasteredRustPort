//! `LCW_Uncomp` extracted from `REDALERT/LCW.CPP`.
//!
//! LCW is the Westwood byte-code decompressor used by the asset pipeline
//! (`LCWPipe` for compressed pipes, `2KEYFRAM` for theatre shape key frames).
//! The compressor lives in `LCWCOMP.ASM` and is out of scope, so only the
//! decoder is migrated.
//!
//! The extraction pins one x86-ism before translation: the long-run branch
//! aligns the destination by truncating a *pointer* to 32 bits, which is a
//! clang error (and a latent bug) on x86_64. `tools/prepare_lcw.py` replaces
//! that cast with `uintptr_t`; `& 0x3` semantics are unchanged.
//!
//! Two further fixes are applied to the generated code by
//! `tools/patch_lcw_output.py`: unaligned word stores become
//! `write_unaligned`, and the out-of-bounds alignment/back-reference pointers
//! become `wrapping_offset`, so a malformed stream behaves like the original
//! instead of relying on UB. See `docs/hybrid-migration.md`.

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

/// Decompress an LCW stream into `dest`.
///
/// Returns the number of destination bytes written. The original has no bounds
/// check: the caller must guarantee `dest` is large enough. The long-run opcode
/// can write up to four bytes past the logical end (the original word-doubling
/// store), so `dest` should have slack.
pub fn uncompress(source: &[u8], dest: &mut [u8]) -> usize {
    let written =
        unsafe { generated::LCW_Uncomp_0(source.as_ptr().cast(), dest.as_mut_ptr().cast(), 0) };
    debug_assert!(written >= 0, "LCW_Uncomp returns a byte count");
    written as usize
}

/// Raw FFI entry point mirroring `LCW_Uncomp(void const *, void *, unsigned long)`.
///
/// The third parameter is unused by the implementation. It is typed `u32` here
/// so the ABI is host-width independent; the original's `unsigned long` is
/// 32-bit on Win32 and 64-bit elsewhere.
///
/// # Safety
/// `source` must point to a valid LCW stream and `dest` to a writable buffer
/// large enough to hold the decompressed data plus four bytes of slack.
#[no_mangle]
pub unsafe extern "C" fn cnc_lcw_uncomp(
    source: *const c_void,
    dest: *mut c_void,
    _length: u32,
) -> i32 {
    generated::LCW_Uncomp_0(source, dest, u64::from(_length))
}
