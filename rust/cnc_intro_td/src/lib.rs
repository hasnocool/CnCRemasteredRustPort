//! `Choose_Side` from `TIBERIANDAWN/INTRO.CPP` / `INTRO.H`.
//!
//! The first Tiberian Dawn unit this repository migrates, found by running the
//! measurement -- preprocess each file under the game's own flags and list the
//! classes its surviving code references -- across all 118 Tiberian Dawn
//! `function.h` files rather than a sample. It found five units referencing no
//! class of their own.
//!
//! **This is not the Red Alert unit, and the constants differ.** The Red Alert
//! `cnc_intro` assigns one global and `HOUSE_GOOD` is 8 there; the Tiberian Dawn
//! one assigns two and its `HOUSE_GOOD` is 0, because its `HousesType` is a
//! shorter enum in which `HOUSE_NONE` is the only negative value and
//! `HOUSE_GOOD` immediately follows it. The two units share a name and nothing
//! else, which is why they are separate crates.
//!
//! Both enums are `Defines.H`'s, verbatim, and both globals are `EXTERNS.H`'s.
//! `patch_intro_td_output.py` refuses a translation whose constants disagree,
//! because the whole module is these two assignments and a value off by one
//! would assign a different house and a different scenario slot.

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

/// The house the player is, as Tiberian Dawn's `Defines.H` spells them.
pub use generated::HousesType;
/// The Brotherhood of Nod.
pub use generated::HousesType_HOUSE_BAD as HOUSE_BAD;
/// The number of houses, which is the length of every array indexed by one.
pub use generated::HousesType_HOUSE_COUNT as HOUSE_COUNT;
/// `HOUSE_GOOD` is 0 here, not the Red Alert 8.
pub use generated::HousesType_HOUSE_GOOD as HOUSE_GOOD;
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
/// Civilians.
pub use generated::HousesType_HOUSE_NEUTRAL as HOUSE_NEUTRAL;
/// No house.
pub use generated::HousesType_HOUSE_NONE as HOUSE_NONE;

/// Which scenario slot the player occupies.
pub use generated::ScenarioPlayerEnum;
/// The number of slots.
pub use generated::ScenarioPlayerEnum_SCEN_PLAYER_COUNT as SCEN_PLAYER_COUNT;
/// The GDI slot, which `Choose_Side` picks.
pub use generated::ScenarioPlayerEnum_SCEN_PLAYER_GDI as SCEN_PLAYER_GDI;
/// The Nod slot.
pub use generated::ScenarioPlayerEnum_SCEN_PLAYER_NOD as SCEN_PLAYER_NOD;
/// No slot.
pub use generated::ScenarioPlayerEnum_SCEN_PLAYER_NONE as SCEN_PLAYER_NONE;

/// `Whom`: which side the player is, the game-wide global.
pub fn whom() -> HousesType {
    unsafe { *generated::Whom_0_get() }
}

/// Set `Whom`, the way the game's own setup does.
pub fn set_whom(house: HousesType) {
    unsafe { *generated::Whom_0_get_mut() = house };
}

/// `ScenPlayer`: which scenario slot the player occupies.
pub fn scen_player() -> ScenarioPlayerEnum {
    unsafe { *generated::ScenPlayer_1_get() }
}

/// Set `ScenPlayer`.
pub fn set_scen_player(slot: ScenarioPlayerEnum) {
    unsafe { *generated::ScenPlayer_1_get_mut() = slot };
}

/// `Choose_Side`: the shipped intro's "pick a side" -- it assigns `Whom =
/// HOUSE_GOOD` *and* `ScenPlayer = SCEN_PLAYER_GDI`, which is the one difference
/// from the Red Alert copy.
pub fn choose_side() {
    unsafe { generated::Choose_Side_2() };
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `Choose_Side`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_td_choose_side() {
    generated::Choose_Side_2();
}

/// `Whom`, read.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_td_whom() -> i32 {
    whom() as i32
}

/// Set `Whom`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_td_set_whom(house: i32) {
    set_whom(house as HousesType);
}

/// `ScenPlayer`, read.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_td_scen_player() -> i32 {
    scen_player() as i32
}

/// Set `ScenPlayer`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_td_set_scen_player(slot: i32) {
    set_scen_player(slot as ScenarioPlayerEnum);
}

/// `HOUSE_GOOD`'s value, for the harness to check both sides agree on.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_td_house_good() -> i32 {
    HOUSE_GOOD as i32
}

/// `SCEN_PLAYER_GDI`'s value.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_td_scen_player_gdi() -> i32 {
    SCEN_PLAYER_GDI as i32
}

/// `HOUSE_COUNT`'s value.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_intro_td_house_count() -> i32 {
    HOUSE_COUNT as i32
}
