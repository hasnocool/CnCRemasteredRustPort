//! `Choose_Side` from `REDALERT/INTRO.CPP` / `INTRO.H`.
//!
//! The smallest closure the `function.h` recipe has found. Measured: after
//! `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file, the unit is 4 live
//! lines whose only external names are `Whom`, `HOUSE_GOOD` and the `HousesType`
//! spelling -- so the closure is two symbols and the module is one assignment.
//!
//! `HOUSE_GOOD` is 8, measured by walking `Defines.H`'s `HousesType`:
//! `HOUSE_NONE` is `-1` and the eight enumerators before `HOUSE_GOOD` are
//! therefore `0` through `7`. `patch_intro_output.py` refuses a translation that
//! spells anything else, because the whole module *is* that assignment -- there
//! is nothing else in it to get wrong, which makes this the one unit where the
//! constant is the behaviour.
//!
//! `Whom` is `EXTERNS.H`'s `extern HousesType Whom;` -- the game's "which side am
//! I" global, which `CONQUER.CPP` and `EVENT.CPP` also read and write. It is a
//! plain process-wide global here, as it is there.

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

/// The house the player is, as `Defines.H`'s `HousesType` spells them.
pub use generated::HousesType;

/// The Brotherhood of Nod.
pub use generated::HousesType_HOUSE_BAD as HOUSE_BAD;
/// The number of houses, which is the length of every array indexed by one.
pub use generated::HousesType_HOUSE_COUNT as HOUSE_COUNT;
/// England.
pub use generated::HousesType_HOUSE_ENGLAND as HOUSE_ENGLAND;
/// France.
pub use generated::HousesType_HOUSE_FRANCE as HOUSE_FRANCE;
/// Germany.
pub use generated::HousesType_HOUSE_GERMANY as HOUSE_GERMANY;
/// The Global Defense Initiative.
pub use generated::HousesType_HOUSE_GOOD as HOUSE_GOOD;
/// Greece.
pub use generated::HousesType_HOUSE_GREECE as HOUSE_GREECE;
/// The Disaster Containment Team.
pub use generated::HousesType_HOUSE_JP as HOUSE_JP;
/// Multi-player house #1.
pub use generated::HousesType_HOUSE_MULTI1 as HOUSE_MULTI1;
/// Multi-player house #2.
pub use generated::HousesType_HOUSE_MULTI2 as HOUSE_MULTI2;
/// Multi-player house #3.
pub use generated::HousesType_HOUSE_MULTI3 as HOUSE_MULTI3;
/// Multi-player house #4.
pub use generated::HousesType_HOUSE_MULTI4 as HOUSE_MULTI4;
/// Multi-player house #5.
pub use generated::HousesType_HOUSE_MULTI5 as HOUSE_MULTI5;
/// Multi-player house #6.
pub use generated::HousesType_HOUSE_MULTI6 as HOUSE_MULTI6;
/// Multi-player house #7.
pub use generated::HousesType_HOUSE_MULTI7 as HOUSE_MULTI7;
/// Multi-player house #8.
pub use generated::HousesType_HOUSE_MULTI8 as HOUSE_MULTI8;
/// Civilians.
pub use generated::HousesType_HOUSE_NEUTRAL as HOUSE_NEUTRAL;
/// No house.
pub use generated::HousesType_HOUSE_NONE as HOUSE_NONE;
/// Spain.
pub use generated::HousesType_HOUSE_SPAIN as HOUSE_SPAIN;
/// Turkey.
pub use generated::HousesType_HOUSE_TURKEY as HOUSE_TURKEY;
/// Ukraine.
pub use generated::HousesType_HOUSE_UKRAINE as HOUSE_UKRAINE;
/// The USSR.
pub use generated::HousesType_HOUSE_USSR as HOUSE_USSR;

/// `Whom`: which side the player is, the game-wide global.
///
/// The shipped `EXTERNS.H` declares it `extern HousesType Whom` and the game
/// reads and writes it from several modules; it is process-wide here too.
pub fn whom() -> HousesType {
    unsafe { *generated::Whom_0_get() }
}

/// Set `Whom`, the way the game's own setup does.
pub fn set_whom(house: HousesType) {
    unsafe { *generated::Whom_0_get_mut() = house };
}

/// `Choose_Side`: the shipped intro's "pick a side" -- it assigns `HOUSE_GOOD`.
///
/// The whole of the module. It takes no argument and returns nothing; it exists
/// because `intro.cpp` is where the game decides, and the decision is one
/// assignment.
pub fn choose_side() {
    unsafe { generated::Choose_Side_1() };
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `Choose_Side`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_choose_side() {
    generated::Choose_Side_1();
}

/// `Whom`, read.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_whom() -> i32 {
    whom() as i32
}

/// Set `Whom`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_set_whom(house: i32) {
    set_whom(house as HousesType);
}

/// `HOUSE_GOOD`'s value, for the harness to check both sides agree on.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_house_good() -> i32 {
    HOUSE_GOOD as i32
}

/// `HOUSE_COUNT`'s value.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_house_count() -> i32 {
    HOUSE_COUNT as i32
}
