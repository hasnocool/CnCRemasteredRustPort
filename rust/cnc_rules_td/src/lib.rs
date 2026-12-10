//! The Tiberian Dawn rules table -- `TIBERIANDAWN/RULES.CPP`, translated.
//!
//! The shipped unit is 52 own live lines and data only: `DifficultyClass`'s
//! default constructor and `RulesClass`'s default constructor. There is no
//! update method, no INI reader and no table accessor in this unit; the one
//! table is `RulesClass::Diff`, an array of `DIFF_COUNT` (three) difficulty
//! records, and the constructors initialise it.
//!
//! The values are the shipped defaults, read off `RULES.CPP:52-66` and
//! `RULES.CPP:104-141` and pinned by `tools/patch_rules_td_output.py`:
//!
//! * difficulty biases are `1`, `RepairDelay` is `0.02` and `BuildDelay` is
//!   `0.03`; only `IsWallDestroyer` starts true;
//! * `PowerEmergencyFraction` is `0x00C0` (192), the ratio/limit pairs are the
//!   shipped hexadecimal spellings, and `InfantryReserve` is `3000`;
//! * `TeslaRatio`/`TeslaLimit` are absent from the shipped initialiser list.
//!   The game's `Rule` is a global (`GLOBALS.CPP:316`), so static
//!   zero-initialisation precedes the constructor; this translation's zeroing
//!   is that observable value.
//!
//! The one-bit `DifficultyClass` flags are full-width `u32` here, as the
//! translator emits them; the unit only reads and writes them as booleans, so
//! the bit packing is not observable.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(unused_parens)]
#![allow(clippy::all)]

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
mod generated;

pub use generated::*;

/// The difficulty level count (`DEFINES.H:222-231`).
pub const DIFF_COUNT: usize = 3;

/// A `DifficultyClass` at the shipped defaults.
pub fn difficulty_default() -> DifficultyClass {
    DifficultyClass::default()
}

/// A `RulesClass` at the shipped defaults, its `Diff` array included.
pub fn rules_default() -> RulesClass {
    RulesClass::default()
}

/// The number of values [`cnc_rules_td_difficulty_snapshot`] writes, in
/// declaration order. Floats are their `f32` bit patterns; the three flags are
/// 0 or 1.
pub const DIFFICULTY_SNAPSHOT_LEN: usize = 12;

/// The number of values [`cnc_rules_td_rules_snapshot`] writes, in declaration
/// order (`Diff` excluded; use [`cnc_rules_td_rules_diff_snapshot`]).
pub const RULES_SNAPSHOT_LEN: usize = 36;

fn difficulty_values(d: &DifficultyClass) -> [i64; DIFFICULTY_SNAPSHOT_LEN] {
    [
        d.FirepowerBias.to_bits() as i64,
        d.GroundspeedBias.to_bits() as i64,
        d.AirspeedBias.to_bits() as i64,
        d.ArmorBias.to_bits() as i64,
        d.ROFBias.to_bits() as i64,
        d.CostBias.to_bits() as i64,
        d.BuildSpeedBias.to_bits() as i64,
        d.RepairDelay.to_bits() as i64,
        d.BuildDelay.to_bits() as i64,
        d.IsBuildSlowdown as i64,
        d.IsWallDestroyer as i64,
        d.IsContentScan as i64,
    ]
}

fn rules_values(r: &RulesClass) -> [i64; RULES_SNAPSHOT_LEN] {
    [
        r.BaseSizeAdd as i64,
        r.PowerSurplus as i64,
        r.AttackInterval as i64,
        r.AttackDelay as i64,
        r.PowerEmergencyFraction as i64,
        r.HelipadRatio as i64,
        r.HelipadLimit as i64,
        r.TeslaRatio as i64,
        r.TeslaLimit as i64,
        r.AARatio as i64,
        r.AALimit as i64,
        r.DefenseRatio as i64,
        r.DefenseLimit as i64,
        r.WarRatio as i64,
        r.WarLimit as i64,
        r.BarracksRatio as i64,
        r.BarracksLimit as i64,
        r.RefineryLimit as i64,
        r.RefineryRatio as i64,
        r.AirstripRatio as i64,
        r.AirstripLimit as i64,
        r.MaxIQ as i64,
        r.IQSuperWeapons as i64,
        r.IQProduction as i64,
        r.IQGuardArea as i64,
        r.IQRepairSell as i64,
        r.IQCrush as i64,
        r.IQScatter as i64,
        r.IQContentScan as i64,
        r.IQAircraft as i64,
        r.IQHarvester as i64,
        r.IQSellBack as i64,
        r.InfantryReserve as i64,
        r.InfantryBaseMult as i64,
        r.IsComputerParanoid as i64,
        r.AllowSuperWeapons as i64,
    ]
}

unsafe fn write_values(out: *mut i64, cap: usize, values: &[i64]) -> usize {
    if out.is_null() || cap < values.len() {
        return 0;
    }
    for (i, value) in values.iter().enumerate() {
        out.add(i).write(*value);
    }
    values.len()
}

/// `DifficultyClass`'s default constructor, for the C ABI.
#[no_mangle]
pub extern "C" fn cnc_rules_td_difficulty_create() -> *mut DifficultyClass {
    Box::into_raw(Box::new(DifficultyClass::default()))
}

/// Release a [`cnc_rules_td_difficulty_create`] result.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_td_difficulty_destroy(d: *mut DifficultyClass) {
    if !d.is_null() {
        drop(Box::from_raw(d));
    }
}

/// `RulesClass`'s default constructor, for the C ABI.
#[no_mangle]
pub extern "C" fn cnc_rules_td_rules_create() -> *mut RulesClass {
    Box::into_raw(Box::new(RulesClass::default()))
}

/// Release a [`cnc_rules_td_rules_create`] result.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_td_rules_destroy(r: *mut RulesClass) {
    if !r.is_null() {
        drop(Box::from_raw(r));
    }
}

/// Write the twelve `DifficultyClass` values in declaration order. Returns the
/// count written, or 0 when the pointers are null or `cap` is too small.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_td_difficulty_snapshot(
    d: *const DifficultyClass,
    out: *mut i64,
    cap: usize,
) -> usize {
    if d.is_null() {
        return 0;
    }
    write_values(out, cap, &difficulty_values(&*d))
}

/// Write the thirty-six `RulesClass` scalar values in declaration order.
/// Returns the count written, or 0 when the pointers are null or `cap` is too
/// small.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_td_rules_snapshot(
    r: *const RulesClass,
    out: *mut i64,
    cap: usize,
) -> usize {
    if r.is_null() {
        return 0;
    }
    write_values(out, cap, &rules_values(&*r))
}

/// Write the twelve values of `RulesClass::Diff[index]`. Returns the count
/// written, or 0 for a null pointer, an out-of-range index or a short buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_rules_td_rules_diff_snapshot(
    r: *const RulesClass,
    index: usize,
    out: *mut i64,
    cap: usize,
) -> usize {
    if r.is_null() || index >= DIFF_COUNT {
        return 0;
    }
    write_values(out, cap, &difficulty_values(&(*r).Diff[index]))
}
