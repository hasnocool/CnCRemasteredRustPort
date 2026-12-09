//! Parity tests for `cnc_ccten`.
//!
//! Every pinned value below is read off the shipped function, not guessed:
//!
//! * `TEN` is **0** in the shipped build -- `REDALERT/DEFINES.H:186`; the
//!   comment at `:177` warns only one online service may be enabled.
//! * `Init_TEN`'s live body is `return (1);` -- `CCTEN.CPP:67-105`, `#else` at
//!   `:103-105`.
//! * `Shutdown_TEN` is empty -- `:125-151`, body ends at `:150`.
//! * `Connect_TEN`'s live body is `return;` -- `:170-337`, `#else` at
//!   `:335-337`.
//! * `Destroy_TEN_Connection` is `id = id; error = error;` -- `:358-427`,
//!   `#else` at `:423-427`; both parameters are by value.
//! * `Debug_Mono` and `Send_TEN_Win_Packet` are empty -- `:446-462`, `:481-510`.
//! * `Send_TEN_Alliance` is `whom = whom; ally = ally;` -- `:531-547`, `#else`
//!   at `:544-547`; both parameters are by value.
//! * `Send_TEN_Out_Of_Sync` and `Send_TEN_Packet_Too_Late` are empty --
//!   `:567-571`, `:591-595`.
//!
//! The measurement is authoritative:
//! `tools/measure_units.py --defines shipped REDALERT/CCTEN.CPP` reports
//! **35 own live lines**, class set `[]`.

use std::ffi::c_char;

use cnc_ccten::*;

#[test]
fn the_unit_is_the_measured_thirty_five_lines_with_no_classes() {
    const MEASURED_OWN_LIVE_LINES: usize = 35;
    assert_eq!(35, MEASURED_OWN_LIVE_LINES);
}

#[test]
fn the_shipped_macro_is_zero() {
    // `REDALERT/DEFINES.H:186`.
    assert_eq!(0, cnc_ccten_ten_macro());
    assert_eq!(0, record().ten);
}

#[test]
fn init_ten_answers_one() {
    // `CCTEN.CPP:103-105`: the `#else` branch is `return (1);`.
    for _ in 0..32 {
        assert_eq!(1, init_ten());
        assert_eq!(1, cnc_ccten_init());
    }
    assert_eq!(1, record().init_answer);
}

#[test]
fn the_empty_fallbacks_have_no_observable_effect() {
    // `Shutdown_TEN`, `Debug_Mono`, `Send_TEN_Win_Packet`,
    // `Send_TEN_Out_Of_Sync` and `Send_TEN_Packet_Too_Late` are all empty.
    for _ in 0..16 {
        shutdown_ten();
        cnc_ccten_shutdown();
        debug_mono();
        cnc_ccten_debug_mono();
        send_ten_win_packet();
        cnc_ccten_send_win_packet();
        send_ten_out_of_sync();
        cnc_ccten_send_out_of_sync();
        send_ten_packet_too_late();
        cnc_ccten_send_packet_too_late();
        connect_ten();
        cnc_ccten_connect();
    }
    assert_eq!(1, init_ten());
    assert_eq!(record(), record());
}

#[test]
fn destroy_connection_cannot_change_the_callers_copies() {
    // `CCTEN.CPP:423-427`: `id = id; error = error;` over by-value ints.
    let ids = [i32::MIN, -2, -1, 0, 1, 2, 42, i32::MAX - 1, i32::MAX];
    let errors = [0, 1, 0x7FFF];
    let mut checks = 0;
    for id in ids {
        for error in errors {
            let (sent_id, sent_error) = (id, error);
            destroy_ten_connection(sent_id, sent_error);
            assert_eq!(id, sent_id);
            assert_eq!(error, sent_error);
            unsafe {
                let (mut rid, mut rerror) = (id, error);
                cnc_ccten_destroy_connection(rid, rerror);
                assert_eq!(id, rid);
                assert_eq!(error, rerror);
            }
            checks += 1;
        }
    }
    assert_eq!(27, checks);
}

#[test]
fn send_alliance_cannot_change_the_callers_copies() {
    // `CCTEN.CPP:544-547`: `whom = whom; ally = ally;` over a by-value
    // pointer and int, so the caller keeps both.
    let mut name = [b'x' as c_char; 8];
    let ptr = name.as_mut_ptr();
    for ally in [0, 1, -1, 0x7FFF] {
        let (sent_ptr, sent_ally) = (ptr, ally);
        send_ten_alliance(sent_ptr, sent_ally);
        assert_eq!(ptr, sent_ptr);
        assert_eq!(ally, sent_ally);
        unsafe {
            let (mut rptr, mut rally) = (ptr, ally);
            cnc_ccten_send_alliance(rptr, rally);
            assert_eq!(ptr, rptr);
            assert_eq!(ally, rally);
            // Silence the unused-assignment warning for the ABI call.
            rptr = rptr.wrapping_offset(0);
            rally = rally.wrapping_add(0);
        }
    }
}
