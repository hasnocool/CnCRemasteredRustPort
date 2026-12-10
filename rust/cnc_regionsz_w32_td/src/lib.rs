//! `TIBERIANDAWN/WIN32LIB/REGIONSZ.CPP` -- `Size_Of_Region`, translated.
//! Measured: 4 own live lines (shipped defines).
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]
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
    use cnc_support::libcshim::*;
    include!("generated.rs");
}
pub use generated::*;

pub fn size_of_region(width: i32, height: i32) -> i64 {
    unsafe { generated::Size_Of_Region(width, height) }
}

#[no_mangle]
pub extern "C" fn cnc_regionsz_w32_td_size_of_region(width: i32, height: i32) -> i64 {
    size_of_region(width, height)
}
