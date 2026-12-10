//! `ConfirmationClass` — `REDALERT/CONFDLG.CPP` / `CONFDLG.H`, translated.
//!
//! The module is the yes/no confirmation dialog. Measured with
//! `tools/measure_units.py --defines shipped`: the unit is **5 own live
//! lines**, and its only definition is `ConfirmationClass::Process(int)`
//! (`CONFDLG.CPP:41-45`), whose whole body is:
//!
//! ```text
//! text;
//! return true;
//! ```
//!
//! `CONFDLG.CPP:48-243` is inside `#if (0)`: the real dialog — the edit box,
//! the two buttons, the gadget list and the input loop — is compiled out in
//! this build, and the string overload
//! `ConfirmationClass::Process(char const *)` has no body here. The shipped
//! `Process(int)` therefore ignores its argument and always confirms.
//!
//! **The closure is empty.** The live body reads no member, writes no member
//! and calls nothing, and `ConfirmationClass` (`CONFDLG.H:39-51`) has no base
//! class, no fields and an empty constructor. `confdlgstub.h` accordingly
//! declares nothing: it only stands where the unused `gadget.h` include was,
//! so the gadget hierarchy does not enter the translation. There is no base to
//! flatten and no recorder to route.
//!
//! **The one piece of shipped state is the private enum**
//! (`CONFDLG.H:42-45`): `BUTTON_YES = 1`, `BUTTON_NO` the next enumerator, so
//! 2. cpp2rust emits both verbatim; they are re-exported here and pinned by the
//! tests and the differential harness.
//!
//! The class is empty, so the translated Rust struct is a zero-sized type and
//! `sizeof` is 0 (the same shape `cnc_cominit`'s `ComInit` has); the C++ empty
//! class is one byte. Nothing is stored on either side, and the wrapper never
//! passes the empty object across the ABI.
//!
//! `ConfirmationClass::Process(int)` is exposed as `process` /
//! `cnc_confdlg_process`; the differential harness compares the C++ and Rust
//! answers over a broad integer corpus and then pins the shipped constants.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;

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
    include!("generated.rs");
}

pub use generated::{
    ConfirmationClass, ConfirmationClass_ConfirmationClassEnum as ConfirmationClassEnum,
    ConfirmationClass_ConfirmationClassEnum_BUTTON_NO as BUTTON_NO,
    ConfirmationClass_ConfirmationClassEnum_BUTTON_YES as BUTTON_YES,
};

/// `ConfirmationClass::Process(int)` (`CONFDLG.CPP:41-45`): the shipped build
/// confirms unconditionally. The argument is evaluated and discarded, as
/// written.
pub fn process(dialog: &mut ConfirmationClass, text: i32) -> bool {
    unsafe { ConfirmationClass::Process_3(dialog, text) }
}

/// The C ABI the differential harness calls: construct the empty class and run
/// the shipped member.
#[no_mangle]
pub unsafe extern "C" fn cnc_confdlg_process(text: i32) -> bool {
    let mut dialog: ConfirmationClass = std::mem::zeroed();
    ConfirmationClass::Process_3(&mut dialog, text)
}

/// `BUTTON_YES` (`CONFDLG.H:43`), for the harness's constant pin.
#[no_mangle]
pub extern "C" fn cnc_confdlg_button_yes() -> i32 {
    BUTTON_YES as i32
}

/// `BUTTON_NO` (`CONFDLG.H:44`), for the harness's constant pin.
#[no_mangle]
pub extern "C" fn cnc_confdlg_button_no() -> i32 {
    BUTTON_NO as i32
}

/// `size_of::<ConfirmationClass>()` for the translation: 0. cpp2rust emits no
/// storage for an empty C++ class, so the Rust struct is zero-sized; the C++
/// empty class is one byte. Pinned so the emptiness is visible.
#[no_mangle]
pub extern "C" fn cnc_confdlg_sizeof_class() -> usize {
    std::mem::size_of::<ConfirmationClass>()
}
