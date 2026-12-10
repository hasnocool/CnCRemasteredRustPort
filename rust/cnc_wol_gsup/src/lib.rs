//! `bSpecialAftermathScenario` and `ScenarioIndex_From_Filename` from
//! `REDALERT/WOL_GSUP.CPP` / `WOL_GSUP.H`.
//!
//! The unit is 3,499 lines and **3,465 of them are dead**: the whole
//! `WOL_GameSetupDialog` class is inside `#ifdef WOLAPI_INTEGRATION`, which the
//! shipped `RedAlert.vcxproj` never defines. Measured, what the shipped build
//! compiles is the sixteen-line tail below the region, and its only external
//! name is `strcmp`.
//!
//! * [`b_special_aftermath_scenario`] compares a scenario description against
//!   seven literal names and answers `true` on a match. The seven are the
//!   Aftermath maps with special units embedded in them; a wrong or missing one
//!   silently excludes a real map from the rule, which is why the patch asserts
//!   each of them.
//! * [`scenario_index_from_filename`] answers `-1` for every filename. Its body
//!   is `#if (0)`'d out in the shipped source -- the lookup was disabled with a
//!   `//PG` marker -- so `-1` is the shipped answer, not a stub.
//!
//! The comparison routes onto `cnc_support::libcshim`'s `cnc_strcmp`, so the
//! semantics are C-string semantics rather than a length-first comparison.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

use std::ffi::{CStr, CString};

/// The seven Aftermath scenario descriptions the shipped function compares
/// against, in the shipped order.
pub const SPECIAL_AFTERMATH_DESCRIPTIONS: [&str; 7] = [
    "Booby Traps (Mega 8 players)",
    "Central Conflict Extreme (Mega 8 players)",
    "Circles of Death (Mega 8 players)",
    "Holy Grounds (Mega 8 players)",
    "Island Wars Extreme (Mega 8 players)",
    "King of the Hills Extreme (Mega 8 players)",
    "The Hills Have Eyes (Mega 8 players)",
];

/// `bSpecialAftermathScenario`: true when the description is one of the seven
/// maps with special Aftermath-only units embedded in them.
///
/// A safe wrapper over the `const char *` the shipped function takes. A string
/// with an interior NUL cannot match any of the seven, and is reported as no
/// match rather than truncated: `strcmp` stops at the NUL, so the shipped
/// function would see only the prefix -- which can only match a description
/// shorter than the prefix, and none of the seven is.
pub fn b_special_aftermath_scenario(description: &str) -> bool {
    let Ok(cstring) = CString::new(description) else {
        return false;
    };
    unsafe { generated::bSpecialAftermathScenario_0(cstring.as_ptr()) }
}

/// `ScenarioIndex_From_Filename`: `-1` for every filename, because the shipped
/// lookup is `#if (0)`'d out.
pub fn scenario_index_from_filename(filename: &str) -> i32 {
    let Ok(cstring) = CString::new(filename) else {
        return -1;
    };
    unsafe { generated::ScenarioIndex_From_Filename_1(cstring.as_ptr()) }
}

/// The same for a caller that already holds a NUL-terminated C string.
pub fn b_special_aftermath_scenario_cstr(description: &CStr) -> bool {
    unsafe { generated::bSpecialAftermathScenario_0(description.as_ptr()) }
}

// ---------------------------------------------------------------------------
// C ABI for the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_wol_gsup_special_aftermath(
    description: *const std::ffi::c_char,
) -> i32 {
    generated::bSpecialAftermathScenario_0(description) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wol_gsup_scenario_index(filename: *const std::ffi::c_char) -> i32 {
    generated::ScenarioIndex_From_Filename_1(filename)
}
