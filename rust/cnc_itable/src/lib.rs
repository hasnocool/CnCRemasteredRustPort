//! `IndexTable` from `REDALERT/ITABLE.CPP`.
//!
//! The sibling of `REDALERT/DTABLE.CPP`: the same 1,443 lines of lookup data,
//! with `unsigned short` elements instead of `long`. No width pre-pass is needed
//! because `unsigned short` is 16 bits on every target CnC runs on.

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

/// The number of entries in [`INDEX_TABLE`].
pub const INDEX_TABLE_LEN: usize = 1424;

/// `IndexTable[index]`.
/// The table, forced exactly once.
///
/// The table is emitted by the normalizer as `static IndexTable_0:
/// OnceLock<__Sync<[u16; 1424]>>` with an explicit init function, so reading it
/// is already exactly-once and thread-safe. This accessor exists to give
/// callers a `&'static [u16]` without exposing the lowered name.
fn table() -> &'static [u16; INDEX_TABLE_LEN] {
    unsafe { generated::IndexTable_0_get() }
}

pub fn index(position: usize) -> Option<u16> {
    table().get(position).copied()
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// `IndexTable[index]`, or 0 when out of range (the C++ side has no bounds
/// check).
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_itable_get(position: usize) -> u16 {
    index(position).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn cnc_itable_len() -> usize {
    INDEX_TABLE_LEN
}
