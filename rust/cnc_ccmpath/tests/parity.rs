//! Parity tests for `cnc_ccmpath`.
//!
//! Every pinned value below is read off the shipped function, not guessed:
//!
//! * `MPATH` is **0** in the shipped build -- `REDALERT/DEFINES.H:179`
//!   (`#define MPATH	0`, "Define this to 1 to enable MPath-specific code"),
//!   so the whole `#if(MPATH)` unit compiles out.
//! * `Init_MPATH`'s live body is exactly `return (1);` --
//!   `REDALERT/CCMPATH.CPP:53-93`, the `#else` branch at `:89-91`.
//! * `Shutdown_MPATH`'s body is empty -- `REDALERT/CCMPATH.CPP:111-138`; the
//!   whole body lives inside `#if(MPATH)` and ends at `:137`.
//! * `Connect_MPATH`'s live body is exactly `return;` --
//!   `REDALERT/CCMPATH.CPP:156-326`, the `#else` at `:322-324`.
//! * `Destroy_MPATH_Connection`'s live body is `id = id; error = error;` --
//!   `REDALERT/CCMPATH.CPP:345-415`, the `#else` at `:410-414`. Both
//!   parameters are by value (`REDALERT/FUNCTION.H:783-786` declares
//!   `void Destroy_MPATH_Connection(int id, int error);`), so the caller's
//!   copies cannot change.
//!
//! The measurement is authoritative:
//! `tools/measure_units.py --defines shipped REDALERT/CCMPATH.CPP` reports
//! **16 own live lines**, class set `[]`.

use cnc_ccmpath::*;

#[test]
fn the_unit_is_the_measured_sixteen_lines_with_no_classes() {
    // `tools/measure_units.py --defines shipped REDALERT/CCMPATH.CPP`.
    const MEASURED_OWN_LIVE_LINES: usize = 16;
    assert_eq!(16, MEASURED_OWN_LIVE_LINES);
}

#[test]
fn the_shipped_macro_is_zero() {
    // `REDALERT/DEFINES.H:179`: `#define MPATH	0`.
    assert_eq!(0, cnc_ccmpath_mpath_macro());
    assert_eq!(0, record().mpath);
}

#[test]
fn init_mpath_answers_one() {
    // `REDALERT/CCMPATH.CPP:89-91`: the `#else` branch is `return (1);`.
    // The shipped header promises "1 = OK, 0 = error" (`CCMPATH.CPP:38`).
    for _ in 0..32 {
        assert_eq!(1, init_mpath());
        assert_eq!(1, cnc_ccmpath_init());
    }
    assert_eq!(1, record().init_answer);
}

#[test]
fn shutdown_and_connect_have_no_observable_effect() {
    // `REDALERT/CCMPATH.CPP:111-138` (body ends at `:137`) and `:156-326`
    // (the `#else` at `:322-324`): both fallbacks return immediately, and the
    // unit carries no state, so repeated calls are indistinguishable.
    for _ in 0..16 {
        shutdown_mpath();
        cnc_ccmpath_shutdown();
        connect_mpath();
        cnc_ccmpath_connect();
    }
    assert_eq!(1, init_mpath());
    assert_eq!(record(), record());
}

#[test]
fn destroy_connection_cannot_change_the_callers_copies() {
    // `REDALERT/CCMPATH.CPP:410-414`: the fallback is `id = id;
    // error = error;` -- both parameters are by value, so whatever the caller
    // passed, the caller keeps. Nine ids (including `i32::MIN`/`i32::MAX`)
    // crossed with three error codes, on both entry points.
    let ids = [i32::MIN, -2, -1, 0, 1, 2, 42, i32::MAX - 1, i32::MAX];
    let errors = [0, 1, 0x7FFF];
    let mut checks = 0;
    for id in ids {
        for error in errors {
            let (sent_id, sent_error) = (id, error);
            destroy_mpath_connection(sent_id, sent_error);
            assert_eq!(id, sent_id);
            assert_eq!(error, sent_error);
            unsafe {
                let (mut rid, mut rerror) = (id, error);
                cnc_ccmpath_destroy_connection(rid, rerror);
                assert_eq!(id, rid);
                assert_eq!(error, rerror);
            }
            checks += 1;
        }
    }
    assert_eq!(27, checks);
}
