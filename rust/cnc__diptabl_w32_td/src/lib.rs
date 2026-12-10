//! `TIBERIANDAWN/WIN32LIB/_DIPTABL.CPP` -- the `Common` letter-frequency order
//! and the `Dipthong` table, translated. Measured: 19 own live lines
//! (shipped defines). Data only, no functions.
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
use std::ffi::c_char;

pub fn common() -> &'static [c_char; 16] {
    unsafe { generated::Common_get() }
}
pub fn dipthong() -> &'static [[c_char; 8]; 16] {
    unsafe { generated::Dipthong_get() }
}

#[no_mangle]
pub extern "C" fn cnc__diptabl_w32_td_common_ptr() -> *const c_char {
    common().as_ptr()
}
#[no_mangle]
pub extern "C" fn cnc__diptabl_w32_td_dipthong_ptr() -> *const c_char {
    dipthong().as_ptr() as *const c_char
}
