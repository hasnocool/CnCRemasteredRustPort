use cnc_itable::{index, INDEX_TABLE_LEN};

#[test]
fn the_table_is_the_expected_length() {
    // The source file is 1,443 lines: 17 of prologue plus 1,424 data entries.
    assert_eq!(INDEX_TABLE_LEN, 1424);
}

#[test]
fn the_entries_are_sixteen_bit() {
    // `unsigned short IndexTable[]`: every entry must fit in 16 bits, which the
    // Rust type guarantees by construction. This test is the reminder of why
    // the element type was worth pinning.
    for i in 0..INDEX_TABLE_LEN {
        let value = index(i).expect("in range");
        assert!(u16::try_from(value).is_ok(), "index {i}");
    }
}

#[test]
fn out_of_range_is_none_not_a_panic() {
    assert_eq!(index(INDEX_TABLE_LEN), None);
    assert_eq!(index(INDEX_TABLE_LEN + 1), None);
    assert_eq!(index(usize::MAX), None);
}
