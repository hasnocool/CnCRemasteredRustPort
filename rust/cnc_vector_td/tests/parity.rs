// read off the shipped class, not guessed
//
// `TIBERIANDAWN/VECTOR.CPP` and `VECTOR.H:327-432`. Every expected value below is
// read from those lines:
//
//   ctor          :409-414  BitArray.Resize((size+7)/8); LastIndex=-1; BitCount=size
//   copy ctor     :432-436  LastIndex=-1, then operator=
//   operator=     :455-466  Fixup, then field copy
//   operator==    :481-492  BitCount equal and every packed byte equal
//   Resize        :503-559  clear only oldsize..size-1 on growth
//   Clear         :561-568  BitCount=0 and BitArray.Clear
//   Reset         :583-604  memset 0x00 over the packed array
//   Set           :606-634  memset 0xFF over the packed array
//   Fixup         :636-665  write Copy back, fetch the new bit
//   First_False   :371-382  first clear bit, or -1 past BitCount
//   First_True    :384-399  first set bit, or -1 past BitCount

use cnc_vector_td::BooleanVector;

#[test]
fn the_constructor_rounds_the_bit_count_up_to_bytes() {
    let vector = BooleanVector::new(9);
    assert_eq!(vector.length(), 9);
    assert_eq!(vector.array_len(), 2);
    assert_eq!(vector.bit_count(), 9);
    assert_eq!(vector.last_index(), -1);
    assert!(!vector.copy_value());

    let empty = BooleanVector::new(0);
    assert_eq!(empty.length(), 0);
    assert_eq!(empty.array_len(), 0);
}

#[test]
fn set_and_get_go_through_the_packed_bits() {
    let mut vector = BooleanVector::new(32);
    vector.set(3, true);
    assert!(vector.is_true(3));
    assert!(vector.get(3));
    assert_eq!(vector.last_index(), 3);
    // The write is pending until a *different* index fetches (`Fixup`), the
    // shipped same-index early-out.
    assert_eq!(vector.byte(0), 0);
    assert!(!vector.get(4)); // operator[] is the only Fixup caller
    assert_eq!(vector.byte(0), 0b0000_1000);

    // Fetching another index commits the pending bit (`Fixup`), then fetching
    // index 3 again reads it back.
    vector.set(5, true);
    assert!(vector.get(3));
    assert_eq!(vector.byte(0), 0b0010_1000);
    assert!(vector.is_true(5));
}

#[test]
fn reset_and_set_all_fill_the_packed_bytes() {
    let mut vector = BooleanVector::new(32);
    vector.set(0, true);
    vector.reset();
    assert_eq!(vector.first_false(), 0);
    for index in 0..4 {
        assert_eq!(vector.byte(index), 0);
    }

    vector.set_all();
    assert_eq!(vector.first_true(), 0);
    assert!(vector.is_true(0));
    assert!(vector.is_true(31));
    for index in 0..4 {
        assert_eq!(vector.byte(index), 0xFF);
    }
}

#[test]
fn first_true_and_first_false_scan_lsb_first() {
    let mut vector = BooleanVector::new(32);
    vector.set(7, true);
    assert_eq!(vector.first_true(), 7);
    assert_eq!(vector.first_false(), 0);

    vector.set_all();
    vector.set(7, false);
    assert_eq!(vector.first_false(), 7);
    assert_eq!(vector.first_true(), 0);
}

#[test]
fn resize_grows_without_touching_the_old_bits() {
    let mut vector = BooleanVector::new(32);
    vector.set(0, true);
    vector.set(31, true);
    assert!(vector.resize(64));
    assert_eq!(vector.length(), 64);
    assert_eq!(vector.array_len(), 8);
    assert!(vector.is_true(0));
    assert!(vector.is_true(31));
    assert!(!vector.is_true(32));
    for index in 4..8 {
        assert_eq!(vector.byte(index), 0);
    }
}

#[test]
fn resize_shrinks_and_resize_zero_clears() {
    let mut vector = BooleanVector::new(64);
    vector.set(63, true);
    assert!(vector.resize(32));
    assert_eq!(vector.length(), 32);
    assert_eq!(vector.array_len(), 4);

    assert!(vector.resize(0));
    assert_eq!(vector.length(), 0);
    assert_eq!(vector.array_len(), 0);
}

#[test]
fn clear_resets_the_bit_count_and_frees_the_array() {
    let mut vector = BooleanVector::new(32);
    vector.set(1, true);
    vector.clear();
    assert_eq!(vector.length(), 0);
    assert_eq!(vector.array_len(), 0);
    assert_eq!(vector.bit_count(), 0);
}

#[test]
fn the_copy_constructor_and_assignment_duplicate_the_bits() {
    let mut original = BooleanVector::new(32);
    original.set(2, true);
    original.set(9, true);

    let mut copy = BooleanVector::from_copy(&original);
    assert_eq!(copy.length(), 32);
    assert!(copy.is_true(2));
    assert!(copy.is_true(9));
    assert!(original.equals(&mut copy));

    // The copy owns its own packed array.
    copy.set(2, false);
    assert!(original.is_true(2));

    let mut assigned = BooleanVector::new(32);
    assigned.assign(&original);
    assert!(assigned.is_true(2));
    assert!(assigned.is_true(9));
    assert!(assigned.equals(&mut original));
}

#[test]
fn equality_requires_the_same_bit_count_and_bytes() {
    let mut a = BooleanVector::new(32);
    let mut b = BooleanVector::new(32);
    assert!(a.equals(&mut b));

    a.set(4, true);
    assert!(!a.get(5)); // commit the pending bit at index 4
    assert!(!a.equals(&mut b));
    b.set(4, true);
    assert!(!b.get(5)); // commit b's pending bit
    assert!(a.equals(&mut b));

    let mut shorter = BooleanVector::new(16);
    assert!(!a.equals(&mut shorter));
}

#[test]
fn the_caller_buffer_constructor_writes_into_the_caller_memory() {
    let mut buffer = [0u8; 8];
    {
        let mut vector = BooleanVector::with_buffer(64, &mut buffer);
        assert_eq!(vector.length(), 64);
        assert_eq!(vector.array_len(), 8);
        vector.set(5, true);
        assert!(vector.is_true(5));
    }
    // The caller owns the array; dropping the vector leaves it intact.
    assert_eq!(buffer[0], 0b0010_0000);
}
