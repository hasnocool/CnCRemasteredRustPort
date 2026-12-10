use cnc_irandom_w32_td::*;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

#[test]
fn get_random_mask_shipped_table() {
    let _g = lock();
    assert_eq!(get_random_mask(0), 1);
    assert_eq!(get_random_mask(1), 1);
    assert_eq!(get_random_mask(2), 3);
    assert_eq!(get_random_mask(3), 3);
    assert_eq!(get_random_mask(4), 7);
    assert_eq!(get_random_mask(5), 7);
    assert_eq!(get_random_mask(7), 7);
    assert_eq!(get_random_mask(8), 15);
    assert_eq!(get_random_mask(61), 63);
    assert_eq!(get_random_mask(255), 255);
    assert_eq!(get_random_mask(256), 511);
    assert_eq!(get_random_mask(i32::MAX), 0x7FFF_FFFF);
    // Hardware shift-count masking: highest bit 31 -> count 32&31=0 -> 0.
    assert_eq!(get_random_mask(-1), 0);
    assert_eq!(get_random_mask(i32::MIN), 0);
}

#[test]
fn random_sequence_from_shipped_seed() {
    let _g = lock();
    reset_randnumb();
    assert_eq!(randnumb(), 0x1234_9876);
    // Verified against the shipped x86 sequence via GNU assembly.
    let want: [(u8, u32); 8] = [
        (0x8b, 0x1269_30bb),
        (0x3d, 0x12d3_605d),
        (0x6f, 0x12a6_c1ae),
        (0x54, 0x124d_83d7),
        (0x6d, 0x129b_066b),
        (0x38, 0x1237_0d35),
        (0x80, 0x126e_1a9a),
        (0xf9, 0x12dd_34cd),
    ];
    for (ret, state) in want {
        assert_eq!(random_byte(), ret);
        assert_eq!(randnumb(), state);
    }
}

#[test]
fn irandom_glibc_sequences() {
    let _g = lock();
    srand(42);
    let got: Vec<i32> = (0..8).map(|_| irandom(0, 100)).collect();
    assert_eq!(got, vec![70, 100, 49, 41, 100, 6, 28, 87]);
    srand(42);
    let got2: Vec<i32> = (0..5).map(|_| irandom(50, 10)).collect();
    assert_eq!(got2, vec![16, 46, 46, 16, 38]);
    srand(42);
    assert_eq!(irandom(5, 5), 5);
    srand(7);
    for _ in 0..5 {
        let v = irandom(0, 1);
        assert!(v == 0 || v == 1);
    }
}
