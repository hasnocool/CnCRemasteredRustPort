use cnc_newdel_w32_td::*;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::LazyLock<std::sync::Mutex<()>> =
        std::sync::LazyLock::new(|| std::sync::Mutex::new(()));
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn scalar_new_forwards_size_and_mem_new() {
    let _g = lock();
    reset();
    let p = op_new(37);
    assert!(!p.is_null());
    assert_eq!(alloc_count(), 1);
    assert_eq!(last_alloc_size(), 37);
    assert_eq!(last_alloc_flags(), 1); // MEM_NEW
    assert_eq!(last_alloc_ptr(), p);
    // Writable.
    unsafe {
        *(p as *mut u8) = 0xAB;
    }
    assert_eq!(unsafe { *(p as *const u8) }, 0xAB);
    op_delete(p);
    assert_eq!(free_count(), 1);
    assert_eq!(last_free_ptr(), p);
}

#[test]
fn array_new_and_delete_forward_same() {
    let _g = lock();
    reset();
    let p = op_new_arr(128);
    assert!(!p.is_null());
    assert_eq!(alloc_count(), 1);
    assert_eq!(last_alloc_size(), 128);
    assert_eq!(last_alloc_flags(), 1);
    op_delete_arr(p);
    assert_eq!(free_count(), 1);
    assert_eq!(last_free_ptr(), p);
}
