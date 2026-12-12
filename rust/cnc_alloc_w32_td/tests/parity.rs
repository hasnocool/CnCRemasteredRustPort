use cnc_alloc_w32_td::*;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
static mut ERROR_CALLS: i64 = 0;
unsafe fn count_error() {
    unsafe {
        ERROR_CALLS += 1;
    }
}

#[test]
fn ram_queries_are_shipped_64mib() {
    let _g = lock();
    reset_globals();
    assert_eq!(ram_free(MEM_NORMAL), 64 * 1024 * 1024);
    assert_eq!(total_ram_free(MEM_NORMAL), 64 * 1024 * 1024);
    assert_eq!(total_ram(), 0);
    assert_eq!(heap_size(MEM_NORMAL), 64 * 1024 * 1024);
    assert_eq!(total_ram(), 64 * 1024 * 1024);
    // Second call reuses the recorded total.
    assert_eq!(heap_size(MEM_NEW), 64 * 1024 * 1024);
}

#[test]
fn alloc_clear_zeroes_and_counts_calls() {
    let _g = lock();
    reset_globals();
    let p = alloc(32, MEM_CLEAR);
    assert!(!p.is_null());
    assert_eq!(memory_calls(), 1);
    let bytes = unsafe { std::slice::from_raw_parts(p as *const u8, 32) };
    assert!(bytes.iter().all(|b| *b == 0));
    free(p);
    assert_eq!(memory_calls(), 0);
    free(std::ptr::null());
    assert_eq!(memory_calls(), 0);
}

#[test]
fn alloc_normal_writable_and_resize_preserves_prefix() {
    let _g = lock();
    reset_globals();
    let p = alloc(8, MEM_NORMAL);
    assert!(!p.is_null());
    unsafe {
        let b = std::slice::from_raw_parts_mut(p as *mut u8, 8);
        b.copy_from_slice(b"ABCDEFGH");
    }
    let q = resize_alloc(p, 64);
    assert!(!q.is_null());
    let bytes = unsafe { std::slice::from_raw_parts(q as *const u8, 8) };
    assert_eq!(bytes, b"ABCDEFGH");
    free(q);
}

#[test]
fn huge_alloc_succeeds_without_memory_error() {
    // Pinned cnc_ulong is u32: the largest request (u32::MAX) is a
    // successful 4GiB malloc on Linux (overcommit), so the shipped
    // failure branch (Memory_Error on null) is unreachable by size.
    let _g = lock();
    reset_globals();
    unsafe {
        ERROR_CALLS = 0;
    }
    set_memory_error(Some(count_error));
    let p = alloc(u32::MAX, MEM_NORMAL);
    assert!(!p.is_null());
    assert_eq!(unsafe { ERROR_CALLS }, 0);
    assert_eq!(memory_calls(), 1);
    free(p);
    assert_eq!(memory_calls(), 0);
    set_memory_error(None);
    let p2 = alloc(32, MEM_NORMAL);
    assert!(!p2.is_null());
    assert_eq!(unsafe { ERROR_CALLS }, 0);
    free(p2);
}

#[test]
fn min_max_ram_globals_roundtrip() {
    let _g = lock();
    reset_globals();
    assert_eq!(min_ram(), 0);
    assert_eq!(max_ram(), 0);
    set_min_ram(123);
    set_max_ram(456);
    assert_eq!(min_ram(), 123);
    assert_eq!(max_ram(), 456);
    reset_globals();
    assert_eq!(min_ram(), 0);
    assert!(memory_error().is_none());
    assert!(memory_error_exit().is_none());
}
