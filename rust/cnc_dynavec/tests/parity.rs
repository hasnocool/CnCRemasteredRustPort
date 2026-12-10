//! Parity pins for `DynamicVectorClass` (`REDALERT/DYNAVEC.CPP`), read off
//! the shipped source. The C++ differential harness
//! (`cpp/harness/dynavec_diff.cpp`) compares the same values against the
//! extraction.

use cnc_dynavec::DynamicVector;

fn contents(v: &DynamicVector) -> Vec<u8> {
    (0..v.count() as u32).map(|i| v.get(i)).collect()
}

#[test]
fn ctor_defaults() {
    let v = DynamicVector::new(4);
    assert_eq!(v.growth_step(), 10);
    assert_eq!(v.count(), 0);
    assert_eq!(v.length(), 4);
}

#[test]
fn grows_from_empty_and_sized() {
    let mut v = DynamicVector::new(0);
    assert!(v.add(10) && v.add(20) && v.add(30));
    assert_eq!(v.length(), 10); // 0 + GrowthStep
    assert_eq!(contents(&v), vec![10, 20, 30]);

    let mut w = DynamicVector::new(4);
    for i in 1..=6u8 {
        assert!(w.add(i));
    }
    assert_eq!(w.length(), 14); // 4 + 10 at the fifth add
}

#[test]
fn refuses_to_grow_caller_array_or_zero_step() {
    let mut storage = [0u8; 4];
    let mut v = unsafe { DynamicVector::from_array(storage.as_ptr(), 4) };
    for i in 1..=4u8 {
        assert!(v.add(i));
    }
    assert!(!v.add(5));
    assert_eq!(storage, [1, 2, 3, 4]);

    let mut z = DynamicVector::new(2);
    assert_eq!(z.set_growth_step(0), 0);
    assert!(z.add(1) && z.add(2));
    assert!(!z.add(3));
}

#[test]
fn add_head_reverses_and_grows() {
    let mut v = DynamicVector::new(2);
    for i in 1..=3u8 {
        assert!(v.add_head(i));
    }
    assert_eq!(contents(&v), vec![3, 2, 1]);
    assert_eq!(v.length(), 12);
}

#[test]
fn id_scans_active_prefix_only() {
    let mut v = DynamicVector::new(8);
    for x in [5u8, 9, 5, 7] {
        v.add(x);
    }
    assert_eq!(v.id(5), 0); // first duplicate
    assert_eq!(v.id(7), 3);
    assert_eq!(v.id(3), -1);
    v.delete_all();
    assert_eq!(v.id(5), -1);
}

#[test]
fn delete_shifts_and_validates() {
    let mut v = DynamicVector::new(8);
    for i in 1..=5u8 {
        v.add(i);
    }
    assert!(v.delete_value(3));
    assert_eq!(contents(&v), vec![1, 2, 4, 5]);
    assert!(!v.delete_value(99));
    assert!(v.delete_index(0));
    assert_eq!(contents(&v), vec![2, 4, 5]);
    assert!(!v.delete_index(-1));
    assert!(!v.delete_index(99));
}

#[test]
fn resize_clamps_count_and_zero_clears() {
    let mut v = DynamicVector::new(8);
    for i in 1..=6u8 {
        v.add(i);
    }
    assert!(v.resize(3));
    assert_eq!(v.count(), 3);
    assert!(v.resize(12));
    assert_eq!(contents(&v), vec![1, 2, 3]);
    assert!(v.resize(0));
    assert_eq!((v.count(), v.length()), (0, 0));
    assert!(v.add(42)); // VectorMax == 0: growth allowed again
    assert_eq!(v.length(), 10);
}

#[test]
fn delete_all_keeps_storage_clear_frees() {
    let mut v = DynamicVector::new(4);
    for i in 1..=3u8 {
        v.add(i);
    }
    v.delete_all();
    assert_eq!((v.count(), v.length()), (0, 4));
    assert_eq!(v.get(0), 1); // bytes remain
    v.clear();
    assert_eq!((v.count(), v.length()), (0, 0));
}
