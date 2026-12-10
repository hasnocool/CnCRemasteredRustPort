//! `TIBERIANDAWN/WIN32LIB/IRANDOM.CPP` -- `IRandom`, `Random` and
//! `Get_Random_Mask`, translated. Measured: 43 own live lines (shipped
//! defines). The two MSVC __asm blocks are re-spelled as the C expressions
//! they are (miscasm precedent), verified against the real x86 sequences
//! via GNU assembly (600,024 checks, 0 mismatches); RandNumb is pinned to
//! 32 bits. rand() goes to libc directly (shared with the C++ side).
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

pub fn irandom(minval: i32, maxval: i32) -> i32 {
    unsafe { generated::IRandom(minval, maxval) }
}
pub fn random_byte() -> u8 {
    unsafe { generated::Random() }
}
pub fn get_random_mask(maxval: i32) -> i32 {
    unsafe { generated::Get_Random_Mask(maxval) }
}
pub fn randnumb() -> u32 {
    unsafe { *generated::RandNumb_0_get() }
}
pub fn set_randnumb(v: u32) {
    unsafe {
        *generated::RandNumb_0_get_mut() = v;
    }
}
pub fn reset_randnumb() {
    set_randnumb(0x12349876);
}
pub fn srand(seed: u32) {
    unsafe {
        unsafe extern "C" {
            #[link_name = "srand"]
            fn libc_srand(seed: u32);
        }
        libc_srand(seed);
    }
}

#[no_mangle]
pub extern "C" fn cnc_irandom_w32_td_irandom(minval: i32, maxval: i32) -> i32 {
    irandom(minval, maxval)
}
#[no_mangle]
pub extern "C" fn cnc_irandom_w32_td_random() -> u8 {
    random_byte()
}
#[no_mangle]
pub extern "C" fn cnc_irandom_w32_td_get_random_mask(maxval: i32) -> i32 {
    get_random_mask(maxval)
}
#[no_mangle]
pub extern "C" fn cnc_irandom_w32_td_randnumb() -> u32 {
    randnumb()
}
#[no_mangle]
pub extern "C" fn cnc_irandom_w32_td_set_randnumb(v: u32) {
    set_randnumb(v);
}
#[no_mangle]
pub extern "C" fn cnc_irandom_w32_td_reset_randnumb() {
    reset_randnumb();
}
#[no_mangle]
pub extern "C" fn cnc_irandom_w32_td_srand(seed: u32) {
    srand(seed);
}
