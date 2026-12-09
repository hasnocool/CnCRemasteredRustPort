//! `REDALERT/UDPADDR.CPP` against the shipped answer.
//!
//! Every expectation here was **read off the shipped function, not guessed**.
//! A first reading sees the dialog's final `return (true)` and the cancel
//! branch's `return (false)`, and concludes the function has two outcomes.
//! It does not: the unconditional `return false;` is *before* `#if (0)//PG`, so
//! the dialog is not compiled and the answer is always `false`. That is the
//! measured value pinned below.

use cnc_udpaddr::*;

#[test]
fn the_shipped_function_always_answers_false() {
    // The live statement above `#if (0)//PG`, not the dead dialog's `true`.
    assert_eq!(get_broadcast_addresses(), false);
}

#[test]
fn the_generated_entry_answers_false() {
    // The translation of `bool Get_Broadcast_Addresses (void)` itself.
    assert_eq!(unsafe { Get_Broadcast_Addresses_0() }, false);
}

#[test]
fn the_abi_answers_false_and_is_stable() {
    for _ in 0..64 {
        assert_eq!(unsafe { cnc_udpaddr_get_broadcast_addresses() }, false);
    }
}

#[test]
fn there_is_no_state_to_change_the_answer() {
    // Nothing is initialised and nothing is read: the shipped unit defines no
    // global, and the dead dialog's INI/filescreen work is compiled out.
    assert_eq!(get_broadcast_addresses(), false);
    unsafe { __cpp2rust_init_globals() };
    assert_eq!(get_broadcast_addresses(), false);
}
