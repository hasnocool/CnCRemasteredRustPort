// read off the shipped function, not guessed
//
// `REDALERT/CONFDLG.CPP` / `CONFDLG.H`. The shipped build's whole live body is
// `ConfirmationClass::Process(int)` at `CONFDLG.CPP:41-45`:
//
//     text;
//     return true;
//
// The real dialog (`CONFDLG.CPP:48-243`) is inside `#if (0)` and the string
// overload has no live body, so the answer is `true` for every argument and
// the empty class carries no state. The private enum is `BUTTON_YES = 1` and
// `BUTTON_NO` the next enumerator, so 2 (`CONFDLG.H:42-45`); the class is
// empty, so nothing is stored.

use cnc_confdlg::{process, ConfirmationClass, BUTTON_NO, BUTTON_YES};

/// The values the harness also compares: `i32::MIN`, `i32::MAX`, -1, 0, 1 and
/// the powers of two around the edges.
const CORPUS: [i32; 16] = [
    i32::MIN,
    i32::MIN + 1,
    -65536,
    -1024,
    -1,
    0,
    1,
    2,
    0x7FFF,
    0x8000,
    0xFFFF,
    0x10000,
    i32::MAX / 2,
    i32::MAX - 1,
    i32::MAX,
    0x1234_5678,
];

#[test]
fn the_shipped_answer_is_true_for_every_argument() {
    let mut dialog = ConfirmationClass::default();
    for value in CORPUS {
        assert_eq!(process(&mut dialog, value), true, "text = {value}");
    }
    // The pinned shipped value, spelled separately from the loop.
    assert_eq!(process(&mut dialog, 0), true);
}

#[test]
fn the_argument_never_changes_the_answer() {
    let mut dialog = ConfirmationClass::default();
    for low in 0..=255 {
        for high in [0, 1, 0x100, 0x7FFF_FFFFu32 as i32] {
            let value = low | high;
            assert_eq!(process(&mut dialog, value), true, "text = {value}");
        }
    }
    for value in [i32::MIN, -1, 0, 1, i32::MAX] {
        let expected = process(&mut dialog, 0);
        assert_eq!(process(&mut dialog, value), expected, "text = {value}");
    }
}

#[test]
fn calling_process_leaves_the_empty_class_unchanged() {
    let mut dialog = ConfirmationClass::default();
    let before = unsafe {
        std::slice::from_raw_parts(
            &dialog as *const ConfirmationClass as *const u8,
            std::mem::size_of::<ConfirmationClass>(),
        )
        .to_vec()
    };
    for value in CORPUS {
        assert_eq!(process(&mut dialog, value), true);
    }
    let after = unsafe {
        std::slice::from_raw_parts(
            &dialog as *const ConfirmationClass as *const u8,
            std::mem::size_of::<ConfirmationClass>(),
        )
    };
    assert_eq!(before.as_slice(), after);
}

#[test]
fn the_private_enum_is_the_shipped_pair() {
    assert_eq!(BUTTON_YES, 1);
    assert_eq!(BUTTON_NO, 2);
    assert_eq!(BUTTON_NO, BUTTON_YES + 1);
}

/// `ConfirmationClass` is an empty class: `CONFDLG.H:39-51` declares no data
/// members, so the translated struct is zero-sized (as `cnc_cominit`'s
/// `ComInit` is) and no call can leave state behind.
#[test]
fn the_class_has_no_state() {
    assert_eq!(
        std::mem::size_of::<ConfirmationClass>(),
        0,
        "an empty class is zero-sized; the shipped class is empty"
    );
}
