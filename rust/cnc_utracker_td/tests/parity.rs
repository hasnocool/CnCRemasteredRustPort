// read off the shipped function, not guessed
//
// `TIBERIANDAWN/UTRACKER.CPP:62-70, 86-113, 121-138, 148-155, 163-171,
// 181-201, 214-234` and the header's inline `Get_Unit_Count`
// (`UTRACKER.H:51`). The shipped `long` is the Win32 four-byte type, so every
// total is pinned through the four-byte stride and the four-byte wire
// conversion; `htonl`/`ntohl` are the big-endian conversion the differential
// also pins on the C++ side.

use cnc_utracker_td::UnitTracker;

/// A positive count is the shipped constructor's supported shape; every value
/// here is read off the unit's own arithmetic.
#[test]
fn the_constructor_reserves_and_clears_every_total() {
    let tracker = UnitTracker::new(5);
    assert_eq!(tracker.get_unit_count(), 5);
    assert!(!tracker.in_network_format());
    assert!(!tracker.get_all_totals().is_null());
    assert_eq!(tracker.totals().len(), 5);
    assert_eq!(tracker.totals(), &[0, 0, 0, 0, 0]);
}

#[test]
fn the_counters_are_indexed_and_start_at_zero() {
    let mut tracker = UnitTracker::new(3);
    tracker.increment_unit_total(0);
    tracker.increment_unit_total(2);
    tracker.increment_unit_total(2);
    tracker.decrement_unit_total(1);

    assert_eq!(tracker.totals(), &[1, -1, 2]);
    assert_eq!(tracker.get_unit_total(0), 1);
    assert_eq!(tracker.get_unit_total(1), -1);
    assert_eq!(tracker.get_unit_total(2), 2);
}

#[test]
fn get_unit_total_is_bounded_by_the_shipped_check() {
    let mut tracker = UnitTracker::new(3);
    tracker.increment_unit_total(2);

    // `UTRACKER.CPP:224-233`: `unit_type >= 0 && unit_type < UnitCount`.
    assert_eq!(tracker.get_unit_total(-1), 0);
    assert_eq!(tracker.get_unit_total(3), 0);
    assert_eq!(tracker.get_unit_total(99), 0);
    assert_eq!(tracker.get_unit_total(2), 1);
}

#[test]
fn the_cleared_totals_follow_increments() {
    let mut tracker = UnitTracker::new(4);
    for unit in 0..4 {
        tracker.increment_unit_total(unit);
    }
    assert_eq!(tracker.totals(), &[1, 1, 1, 1]);
    tracker.clear_unit_total();
    assert_eq!(tracker.totals(), &[0, 0, 0, 0]);
}

#[test]
fn network_format_is_the_big_endian_conversion_once() {
    let mut tracker = UnitTracker::new(2);
    tracker.increment_unit_total(0); // 1 -> 0x01000000
    tracker.increment_unit_total(1);
    tracker.increment_unit_total(1); // 2 -> 0x02000000

    tracker.to_network_format();
    assert!(tracker.in_network_format());
    assert_eq!(tracker.totals(), &[16_777_216, 33_554_432]);

    // The shipped `if (!InNetworkFormat)` guard makes the second call a no-op.
    tracker.to_network_format();
    assert_eq!(tracker.totals(), &[16_777_216, 33_554_432]);

    tracker.to_pc_format();
    assert!(!tracker.in_network_format());
    assert_eq!(tracker.totals(), &[1, 2]);
}

#[test]
fn pc_format_does_nothing_until_the_totals_are_in_network_order() {
    let mut tracker = UnitTracker::new(2);
    tracker.increment_unit_total(0);
    tracker.increment_unit_total(1);

    tracker.to_pc_format();
    assert!(!tracker.in_network_format());
    assert_eq!(tracker.totals(), &[1, 1]);

    tracker.to_network_format();
    tracker.to_pc_format();
    assert_eq!(tracker.totals(), &[1, 1]);
}

#[test]
fn a_negative_total_is_all_ones_on_the_wire() {
    let mut tracker = UnitTracker::new(1);
    tracker.decrement_unit_total(0);
    assert_eq!(tracker.get_unit_total(0), -1);

    tracker.to_network_format();
    assert_eq!(tracker.get_unit_total(0), -1); // 0xFFFFFFFF either way
    tracker.to_pc_format();
    assert_eq!(tracker.get_unit_total(0), -1);
}

#[test]
fn the_totals_stride_is_the_shipped_four_bytes() {
    let mut tracker = UnitTracker::new(2);
    tracker.increment_unit_total(1);

    // The pointer is the shipped `long *`: four bytes per entry on Win32.
    let base = tracker.get_all_totals() as *const u8;
    let bytes = unsafe { std::slice::from_raw_parts(base, 8) };
    assert_eq!(&bytes[0..4], &0i32.to_ne_bytes());
    assert_eq!(&bytes[4..8], &1i32.to_ne_bytes());
}

#[test]
fn the_allocation_is_independent_of_the_count() {
    let mut tracker = UnitTracker::new(8);
    tracker.increment_unit_total(7);
    assert_eq!(tracker.get_unit_count(), 8);
    assert_eq!(tracker.get_unit_total(7), 1);
    assert_eq!(tracker.get_unit_total(6), 0);
}
