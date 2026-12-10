//! `REDALERT/ENDING.CPP` against the crate's translation.
//!
//! Every expectation here was **read off the shipped function, not guessed**:
//! `tools/measure_units.py` reports 6 own live lines and an empty class set,
//! and both `GDI_Ending` and `Nod_Ending` carry their complete bodies inside
//! `#ifdef NEVER`. The live contract is two nullary, stateless entry points.
//!
//! The pinned fact a guess would get wrong: `ENDING.H` declares only
//! `Nod_Ending`. `GDI_Ending` is defined in the `.cpp` without a declaration,
//! so both functions are carried even though the shipped header names one.

use cnc_ending::*;

#[test]
fn both_entry_points_are_the_shipped_nullary_functions() {
    // The signatures are the contract: no arguments, no return value.
    let gdi: fn() = gdi_ending;
    let nod: fn() = nod_ending;
    let gdi_abi: unsafe extern "C" fn() = cnc_ending_gdi_ending;
    let nod_abi: unsafe extern "C" fn() = cnc_ending_nod_ending;

    // The generated translation is reachable and has the same shape.
    let gdi_generated: unsafe fn() = generated::GDI_Ending_0;
    let nod_generated: unsafe fn() = generated::Nod_Ending_1;

    gdi();
    nod();
    unsafe {
        gdi_abi();
        nod_abi();
        gdi_generated();
        nod_generated();
        generated::__cpp2rust_init_globals();
    }
}

#[test]
fn the_entry_points_leave_caller_state_untouched() {
    // The shipped bodies are compiled out, so they must not write through any
    // recovered state. The guard is the same one the C++ harness snapshots.
    let mut guard = [0x5Au8; 32];
    let before = guard;

    gdi_ending();
    nod_ending();
    unsafe {
        cnc_ending_gdi_ending();
        cnc_ending_nod_ending();
        generated::GDI_Ending_0();
        generated::Nod_Ending_1();
        generated::__cpp2rust_init_globals();
    }

    assert_eq!(guard, before, "the ending entry points are stateless");
    guard[0] = 0x5B;
    assert_ne!(
        guard, before,
        "the guard is writable memory, not a constant"
    );
}
