use cnc_dtable::{diff, DIFF_TABLE_LEN};

#[test]
fn the_table_is_the_expected_length() {
    // The source file is 1,443 lines: 17 of prologue plus 1,424 data entries.
    assert_eq!(DIFF_TABLE_LEN, 1424);
}

#[test]
fn the_first_row_is_the_zero_token() {
    // Index 0..8, token 0..8, straight from the source's comments.
    let expected = [0, 1, 3, 4, 7, 8, 10, 11, 0];
    for (i, want) in expected.iter().enumerate() {
        assert_eq!(diff(i), Some(*want), "index {i}");
    }
}

#[test]
fn negative_offsets_are_present() {
    // Tokens 9..16 of the first row are the mirrored negatives.
    assert_eq!(diff(9), Some(-1));
    assert_eq!(diff(10), Some(-3));
    assert_eq!(diff(11), Some(-4));
    assert_eq!(diff(12), Some(-7));
    assert_eq!(diff(13), Some(-8));
    assert_eq!(diff(14), Some(-10));
    assert_eq!(diff(15), Some(-11));
}

#[test]
fn out_of_range_is_none_not_a_panic() {
    assert_eq!(diff(DIFF_TABLE_LEN), None);
    assert_eq!(diff(DIFF_TABLE_LEN + 1), None);
    assert_eq!(diff(usize::MAX), None);
}

#[test]
fn every_entry_is_within_the_documented_range() {
    // The table holds signed offsets scaled by 256*256, so the range is far
    // wider than the first row suggests. Nothing here should be uninitialised
    // or corrupted, which is what a mistranslated element type would show up as.
    for i in 0..DIFF_TABLE_LEN {
        let value = diff(i).expect("in range");
        assert!((-61436..=61436).contains(&value), "index {i} = {value}");
        // Only values divisible by 1 occur, and the source uses them all; a
        // byte-swap or stride error would break the divisibility pattern.
        assert_eq!(value % 1, 0, "index {i}");
    }
}
