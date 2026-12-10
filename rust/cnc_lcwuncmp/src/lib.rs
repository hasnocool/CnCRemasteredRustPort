//! `LCW_Uncompress` from `REDALERT/LCWUNCMP.CPP`.
//!
//! This is the older of the two LCW decoders in the tree (`LCW.CPP`'s
//! `LCW_Uncomp` is the newer one, migrated in `cnc_lcw`). The IFF reader uses
//! this one, so both are needed.
//!
//! The only pre-pass is the Win32 width pin: the return type is
//! `unsigned long`, 32 bits on the target and 64 on x86_64 Linux.
//! `tools/prepare_lcwuncmp.py` rewrites it (and the `__cdecl`, which has no
//! meaning on this host).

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

/// Decompress an LCW stream into `dest`, returning the bytes written.
///
/// As with `LCW_Uncomp`, the caller is responsible for sizing `dest`; the
/// original has no bounds check and the long-run opcode can write a few bytes
/// past the logical end.
pub fn uncompress(source: &[u8], dest: &mut [u8]) -> u32 {
    unsafe {
        generated::LCW_Uncompress_0(
            source.as_ptr().cast_mut().cast(),
            dest.as_mut_ptr().cast(),
            0,
        )
    }
}

/// Raw FFI entry point mirroring `LCW_Uncompress(void *, void *, unsigned long)`.
///
/// # Safety
/// `source` must hold a valid LCW stream and `dest` be writable for the
/// decompressed size plus slack.
#[no_mangle]
pub unsafe extern "C" fn cnc_lcw_uncompress(
    source: *const c_void,
    dest: *mut c_void,
    _length: u32,
) -> u32 {
    generated::LCW_Uncompress_0(source as *mut c_void, dest, _length)
}
