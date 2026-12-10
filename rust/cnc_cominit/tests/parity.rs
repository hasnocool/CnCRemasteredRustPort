//! `ComInit` reference tests.
//!
//! Every value here is read off the shipped function, not guessed -- the shipped
//! function being the delivered C++ constructor and destructor, which the
//! differential harness (`cpp/harness/cominit_diff.cpp`) runs side by side with
//! this translation through the same counting stub.
//!
//! The interesting coverage is not arithmetic, because the unit has none. It is
//! the one property a first reading gets wrong: `HRESULT` is `winerror.h`'s
//! `typedef long`, and `long` is **32 bits** on the game's Windows target even
//! though it is 64 on this host. A translation that carried the host's width
//! would answer 8 here.
//!
//! The constructor and destructor paths are not exercised from this file: they
//! call `OleInitialize`/`OleUninitialize`, which the harness's `cominitstub.cpp`
//! defines and the test binary does not link. The harness is where both paths are
//! driven and counted (`cnc_cominit_construct`/`cnc_cominit_destruct`, compiled
//! under the `differential-harness` feature for exactly that reason). What this
//! file can pin without the stub is the width and the empty-class layout, which
//! is everything the shipped class has besides the two calls.

use cnc_cominit::HRESULT;

/// `winerror.h`'s `typedef long HRESULT;`, narrowed to the shipped 32 bits.
#[test]
fn hresult_is_the_shipped_four_bytes() {
    assert_eq!(
        std::mem::size_of::<HRESULT>(),
        4,
        "the shipped Windows long is 32 bits; this host's long is 64"
    );
}

/// `HRESULT` is signed: the shipped typedef is `long`, not `unsigned long`, and
/// `OleInitialize`'s failure values are negative (`E_FAIL` and friends). A
/// translation that spelled it unsigned would make every failure code a large
/// positive number.
#[test]
fn hresult_is_signed() {
    let failure: HRESULT = -1;
    assert_eq!(failure, -1, "a failed HRESULT is negative");
}

/// `ComInit` is an empty class: the shipped header declares no data members, so
/// the object is zero-sized and the file-scope instance occupies no storage.
/// That is what makes the load-time construction the whole of the state.
#[test]
fn the_class_has_no_state() {
    assert_eq!(
        std::mem::size_of::<cnc_cominit::ComInit>(),
        0,
        "an empty class is zero-sized; the shipped class is empty"
    );
}
