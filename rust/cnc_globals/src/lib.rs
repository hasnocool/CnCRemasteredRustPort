//! The Red Alert globals from `REDALERT/GLOBALS.CPP`.
//!
//! The unit is 818 lines of namespace-scope variable definitions and owns
//! no functions: every heap, every debug flag, the rules database, the
//! palettes, the event queues and the network manager are defined here.
//! Measured with `tools/measure_units.py --defines shipped`, the unit is
//! **208 own live lines** (228 with the umbrella on).
//!
//! The unit includes `function.h`; the closure that umbrella supplies is
//! carried by `cpp/extracted/globals/globalsstub.h`, translated with the
//! unit so the Rust and C++ halves of the differential harness run the
//! same closure: the shipped build defines, the enumerations and counts,
//! `fixed` (verbatim `FIXED.H`/`FIXED.CPP`), and every instantiated class
//! narrowed to its reached surface. The `MissionControlClass` constructor
//! is the shipped one (`MISSION.CPP:529-541`); `tools/patch_globals_output.py`
//! restores it after the normaliser drops cpp2rust's default-constructor
//! machinery.
//!
//! Each global is a `OnceLock`-backed static in `generated.rs` with
//! `<Name>_<n>_get()` / `<Name>_<n>_get_mut()` accessors. The safe wrappers
//! below hand out plain values; [`snapshot`] flattens the whole live set
//! into the order `cpp/harness/globals_diff.cpp` builds on the C++ side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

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

    // `fixed`'s copy machinery is dropped by cpp2rust; re-add it over the
    // same 32-bit `Raw` field the shipped operators compare, exactly as
    // `cnc_rules` does for its closure.
    impl std::clone::Clone for fixed {
        fn clone(&self) -> Self {
            unsafe { std::ptr::read(self) }
        }
    }
    impl std::marker::Copy for fixed {}
    impl std::cmp::PartialEq for fixed {
        fn eq(&self, other: &Self) -> bool {
            unsafe { (*self).Data.Raw == (*other).Data.Raw }
        }
    }
    impl std::cmp::Eq for fixed {}

    impl std::cmp::PartialOrd for fixed {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            unsafe { (*self).Data.Raw.partial_cmp(&(*other).Data.Raw) }
        }
    }
    impl std::cmp::Ord for fixed {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            unsafe { (*self).Data.Raw.cmp(&(*other).Data.Raw) }
        }
    }

    // `MissionControlClass` carries two `fixed` rates; give it the copy
    // machinery its fields already have so the array global is copyable.
    impl std::clone::Clone for MissionControlClass {
        fn clone(&self) -> Self {
            unsafe { std::ptr::read(self) }
        }
    }
    impl std::marker::Copy for MissionControlClass {}

    /// The 32-bit raw value of a `fixed` (the shipped `Data.Raw`).
    pub fn fixed_raw(value: fixed) -> u32 {
        unsafe { value.Data.Raw }
    }
}
pub use generated::*;

mod abi;

/// The screen width the shipped `WIN32` block initialises (`3072`).
pub fn screen_width() -> i32 {
    unsafe { *ScreenWidth_119_get() }
}

/// The screen height the shipped `WIN32` block initialises (`3072`).
pub fn screen_height() -> i32 {
    unsafe { *ScreenHeight_120_get() }
}

/// The current frame number (`Frame`, `GLOBALS.CPP:346`).
pub fn frame() -> i64 {
    unsafe { *Frame_149_get() as i64 }
}

/// Set the current frame number.
pub fn set_frame(value: i64) {
    unsafe { *Frame_149_get_mut() = value as i32 }
}

/// The multiplayer random seed (`Seed`, `GLOBALS.CPP:687`).
pub fn seed() -> i32 {
    unsafe { *Seed_219_get() }
}

/// Set the multiplayer random seed.
pub fn set_seed(value: i32) {
    unsafe { *Seed_219_get_mut() = value }
}

/// The sidebar buildable level (`BuildLevel`, shipped `10`).
pub fn build_level() -> i32 {
    unsafe { *BuildLevel_181_get() }
}

/// Set the sidebar buildable level.
pub fn set_build_level(value: i32) {
    unsafe { *BuildLevel_181_get_mut() = value }
}

/// The cheat-key debug flag (`Debug_Cheat`, shipped `false`).
pub fn debug_cheat() -> bool {
    unsafe { *Debug_Cheat_43_get() }
}

/// Set the cheat-key debug flag.
pub fn set_debug_cheat(value: bool) {
    unsafe { *Debug_Cheat_43_get_mut() = value }
}

/// The pending speech sample (`SpeakQueue`, shipped `VOX_NONE` = -1).
pub fn speak_queue() -> i8 {
    unsafe { *SpeakQueue_146_get() }
}

/// Set the pending speech sample.
pub fn set_speak_queue(value: i8) {
    unsafe { *SpeakQueue_146_get_mut() = value }
}

/// One `WindowList` cell (`GLOBALS.CPP:696-725`), `None` out of range.
pub fn window_list(row: usize, col: usize) -> Option<i32> {
    let list = unsafe { WindowList_221_get() };
    list.get(row).and_then(|r| r.get(col)).copied()
}

/// Set one `WindowList` cell; `false` out of range.
pub fn set_window_list(row: usize, col: usize, value: i32) -> bool {
    let list = unsafe { WindowList_221_get_mut() };
    match list.get_mut(row).and_then(|r| r.get_mut(col)) {
        Some(cell) => {
            *cell = value;
            true
        }
        None => false,
    }
}

/// One house's formation speed (`TeamFormData[house].TeamSpeed[index]`).
pub fn team_speed(house: usize, index: usize) -> Option<i8> {
    let data = unsafe { TeamFormData_91_get() };
    data.get(house)
        .and_then(|h| h.TeamSpeed.get(index))
        .copied()
}

/// Set one house's formation speed; `false` out of range.
pub fn set_team_speed(house: usize, index: usize, value: i8) -> bool {
    let data = unsafe { TeamFormData_91_get_mut() };
    match data.get_mut(house).and_then(|h| h.TeamSpeed.get_mut(index)) {
        Some(cell) => {
            *cell = value;
            true
        }
        None => false,
    }
}

/// The flat snapshot of the whole live set, in `abi.rs`'s documented order.
pub fn snapshot() -> Vec<i64> {
    abi::snapshot_values()
}
