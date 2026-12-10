//! `DiffTable` from `REDALERT/DTABLE.CPP`.
//!
//! The file is 1,443 lines of nothing but a lookup table: no includes, no
//! classes, no code. It is the simplest shape in the tree and the template for
//! `cnc_itable`, its sibling.
//!
//! One pre-pass: the original declares `long DiffTable[]`, and Win32 `long` is
//! 32 bits while x86_64 `long` is 64. Left unpinned the table would silently
//! double in stride, so `tools/prepare_data_tables.py` rewrites it to `int32_t`.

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

/// The number of entries in [`DIFF_TABLE`].
pub const DIFF_TABLE_LEN: usize = 1424;

/// `DiffTable[index]`.
/// The table, forced exactly once.
///
/// cpp2rust emits the table as `static mut LazyCell<...>`, and `LazyCell` is
/// `!Sync`: forcing it from several threads at once races and poisons the cell
/// (`LazyCell instance has previously been poisoned`). `get_or_init` runs the
/// closure once, under the lock, so exactly one thread ever forces it.
fn table() -> &'static [i32; DIFF_TABLE_LEN] {
    unsafe { generated::DiffTable_0_get() }
}

pub fn diff(index: usize) -> Option<i32> {
    table().get(index).copied()
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

/// `DiffTable[index]`, or 0 when out of range (the C++ side has no bounds check).
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_dtable_get(index: usize) -> i32 {
    diff(index).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn cnc_dtable_len() -> usize {
    DIFF_TABLE_LEN
}
