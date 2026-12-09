//! `REDALERT/STUB.CPP` reference tests.
//!
//! The unit is one `printf` and an implicit `return 0`; the differential
//! harness (`cpp/harness/stub_diff.cpp`) is what compares the printed bytes
//! against the shipped C++ body. These tests pin the part that is visible from
//! Rust: the entry point exists, returns zero, and is idempotent.

/// The shipped body returns nothing, and `int main`'s fall-through is zero.
#[test]
fn run_returns_zero() {
    assert_eq!(cnc_stub::run(), 0);
}

/// The C ABI entry point is the same body, so the harness and Rust agree.
#[test]
fn the_c_abi_entry_point_returns_zero() {
    assert_eq!(unsafe { cnc_stub::cnc_stub_main() }, 0);
}

/// Printing is a side effect with no state: a second call returns zero again
/// and prints again. Nothing accumulates.
#[test]
fn calling_twice_is_the_same_call() {
    assert_eq!(cnc_stub::run(), 0);
    assert_eq!(cnc_stub::run(), 0);
}
