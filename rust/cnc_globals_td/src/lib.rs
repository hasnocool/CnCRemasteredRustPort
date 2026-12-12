//! The Tiberian Dawn globals from `TIBERIANDAWN/GLOBALS.CPP`.
//!
//! The unit is 1052 lines of namespace-scope variable definitions and owns
//! no functions: every heap, every debug flag, the rules database, the
//! event queues and the network manager are defined here. Measured with
//! `tools/measure_units.py --defines shipped`, the unit is **392 own live
//! lines** (394 with the umbrella on).
//!
//! The unit includes `function.h`; the closure that umbrella supplies is
//! carried by `cpp/extracted/globals_td/globalsstub.h`, translated with the
//! unit so the Rust and C++ halves of the differential harness run the
//! same closure: the shipped build defines (`PATCH`, `WIN32`), the
//! enumerations and counts, and every instantiated class narrowed to its
//! reached surface. Unlike the RA twin this unit owns no `fixed` global,
//! so there is no `fixed.h`/`fixed.cpp` pair.
//!
//! Each global is a `OnceLock`-backed static in `generated.rs` with
//! `<Name>_<n>_get()` / `<Name>_<n>_get_mut()` accessors. The safe wrappers
//! below hand out plain values; [`snapshot`] flattens the whole live set
//! into the order `cpp/harness/globals_td_diff.cpp` builds on the C++ side.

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
}
pub use generated::*;

mod abi;

/// The screen width the shipped definition initialises (`1536`).
pub fn screen_width() -> i32 {
    unsafe { *ScreenWidth_232_get() }
}

/// The screen height the shipped definition initialises (`1536`).
pub fn screen_height() -> i32 {
    unsafe { *ScreenHeight_233_get() }
}

/// The current frame number (`Frame`, `GLOBALS.CPP:174`).
pub fn frame() -> i64 {
    unsafe { *Frame_63_get() as i64 }
}

/// Set the current frame number.
pub fn set_frame(value: i64) {
    unsafe { *Frame_63_get_mut() = value as i32 }
}

/// The multiplayer random seed (`Seed`, `GLOBALS.CPP:903`).
pub fn seed() -> i32 {
    unsafe { *Seed_201_get() }
}

/// Set the multiplayer random seed.
pub fn set_seed(value: i32) {
    unsafe { *Seed_201_get_mut() = value }
}

/// The sidebar buildable level (`BuildLevel`, shipped `3`).
pub fn build_level() -> u32 {
    unsafe { *BuildLevel_102_get() }
}

/// Set the sidebar buildable level.
pub fn set_build_level(value: u32) {
    unsafe { *BuildLevel_102_get_mut() = value }
}

/// The cheat-key debug flag (`Debug_Cheat`, shipped `false`).
pub fn debug_cheat() -> bool {
    unsafe { *Debug_Cheat_3_get() }
}

/// Set the cheat-key debug flag.
pub fn set_debug_cheat(value: bool) {
    unsafe { *Debug_Cheat_3_get_mut() = value }
}

/// The pending speech sample (`SpeakQueue`, shipped `VOX_NONE` = -1).
pub fn speak_queue() -> i8 {
    unsafe { *SpeakQueue_57_get() }
}

/// Set the pending speech sample.
pub fn set_speak_queue(value: i8) {
    unsafe { *SpeakQueue_57_get_mut() = value }
}

/// The PATCH compatibility flag (`IsV107`, shipped `false`).
pub fn is_v107() -> bool {
    unsafe { *IsV107_37_get() }
}

/// Set the PATCH compatibility flag.
pub fn set_is_v107(value: bool) {
    unsafe { *IsV107_37_get_mut() = value }
}

/// One `WindowList` cell (`GLOBALS.CPP:913-937`), `None` out of range.
pub fn window_list(row: usize, col: usize) -> Option<i32> {
    let list = unsafe { WindowList_204_get() };
    list.get(row).and_then(|r| r.get(col)).copied()
}

/// Set one `WindowList` cell; `false` out of range.
pub fn set_window_list(row: usize, col: usize, value: i32) -> bool {
    let list = unsafe { WindowList_204_get_mut() };
    match list.get_mut(row).and_then(|r| r.get_mut(col)) {
        Some(cell) => {
            *cell = value;
            true
        }
        None => false,
    }
}

/// One multiplayer graphics colour (`MPlayerGColors[index]`), `None` out
/// of range.
pub fn mplayer_gcolor(index: usize) -> Option<i32> {
    unsafe { MPlayerGColors_140_get() }.get(index).copied()
}

/// Set one multiplayer graphics colour; `false` out of range.
pub fn set_mplayer_gcolor(index: usize, value: i32) -> bool {
    match unsafe { MPlayerGColors_140_get_mut() }.get_mut(index) {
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
