use cnc_mem_w32_td::*;
use std::ffi::c_void;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::LazyLock<std::sync::Mutex<()>> =
        std::sync::LazyLock::new(|| std::sync::Mutex::new(()));
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn pool() -> Vec<u64> {
    vec![0u64; 8192]
}
fn ptr(v: &[u64]) -> *mut c_void {
    v.as_ptr() as *mut c_void
}
fn off(base: *const u8, p: *const c_void) -> usize {
    (p as usize) - (base as usize)
}

const POOL_SIZE: i64 = 65536;

fn expected_avail() -> i64 {
    let free_para = ((POOL_SIZE as usize - std::mem::size_of::<MemPool>()) >> 4) as i64;
    (free_para << 4) - std::mem::size_of::<MemChain>() as i64
}

#[test]
fn init_rejects_null_zero_and_subparagraph() {
    let _g = lock();
    reset();
    let mut buf = pool();
    assert_eq!(mem_init(std::ptr::null_mut(), POOL_SIZE), 0);
    assert_eq!(mem_init(ptr(&buf), 0), 0);
    assert_eq!(mem_init(ptr(&buf), 15), 0);
    assert_eq!(mem_init(ptr(&buf), POOL_SIZE), 1);
    assert_eq!(mem_pool_size(ptr(&buf)), expected_avail());
    assert_eq!(mem_avail(ptr(&buf)), expected_avail());
    assert_eq!(mem_largest_avail(ptr(&buf)), expected_avail());
}

#[test]
fn alloc_find_free_cycle_reuses_block() {
    let _g = lock();
    reset();
    let mut buf = pool();
    let base = buf.as_ptr() as *const u8;
    let poolptr = ptr(&buf);
    assert_eq!(mem_init(poolptr, POOL_SIZE), 1);
    let before = mem_avail(poolptr);
    let p = mem_alloc(poolptr, 100, 42);
    assert!(!p.is_null());
    // First block sits right past the pool header and its chain node.
    assert_eq!(
        off(base, p),
        std::mem::size_of::<MemPool>() + std::mem::size_of::<MemChain>()
    );
    assert_eq!(mem_get_id(p), 42);
    assert_eq!(mem_find(poolptr, 42), p);
    assert!(mem_find(poolptr, 43).is_null());
    unsafe {
        std::ptr::write_bytes(p as *mut u8, 0x5A, 100);
    }
    assert_eq!(unsafe { *(p as *const u8) }, 0x5A);
    // 100 bytes + 40 header rounded to paragraphs = 144 bytes consumed.
    assert_eq!(before - mem_avail(poolptr), 144);
    assert_eq!(mem_free(poolptr, p), 1);
    assert_eq!(mem_avail(poolptr), before);
    assert!(mem_find(poolptr, 42).is_null());
    let p2 = mem_alloc(poolptr, 100, 7);
    assert_eq!(p2, p);
    assert_eq!(mem_get_id(p2), 7);
}

#[test]
fn alloc_failures_return_null() {
    let _g = lock();
    reset();
    let mut buf = pool();
    let poolptr = ptr(&buf);
    assert_eq!(mem_init(poolptr, POOL_SIZE), 1);
    assert!(mem_alloc(std::ptr::null_mut(), 100, 1).is_null());
    assert!(mem_alloc(poolptr, 0, 1).is_null());
    assert!(mem_alloc(poolptr, 1 << 30, 1).is_null());
}

#[test]
fn oldest_is_lru_and_skips_locked_and_in_use() {
    let _g = lock();
    reset();
    let mut buf = pool();
    let poolptr = ptr(&buf);
    assert_eq!(mem_init(poolptr, POOL_SIZE), 1);
    let a = mem_alloc(poolptr, 100, 1);
    let b = mem_alloc(poolptr, 100, 2);
    assert_eq!(mem_find_oldest(poolptr), a);
    mem_reference(a);
    assert_eq!(mem_find_oldest(poolptr), b);
    mem_lock_block(b);
    assert_eq!(mem_find_oldest(poolptr), a);
    mem_in_use(a);
    assert!(mem_find_oldest(poolptr).is_null());
}

#[test]
fn free_oldest_frees_lru_block() {
    let _g = lock();
    reset();
    let mut buf = pool();
    let poolptr = ptr(&buf);
    assert_eq!(mem_init(poolptr, POOL_SIZE), 1);
    let a = mem_alloc(poolptr, 100, 1);
    let b = mem_alloc(poolptr, 100, 2);
    assert_eq!(mem_free_oldest(poolptr), a);
    assert!(mem_find(poolptr, 1).is_null());
    assert_eq!(mem_find(poolptr, 2), b);
}

#[test]
fn cleanup_coalesces_and_moves_blocks_down() {
    let _g = lock();
    reset();
    let mut buf = pool();
    let base = buf.as_ptr() as *const u8;
    let poolptr = ptr(&buf);
    assert_eq!(mem_init(poolptr, POOL_SIZE), 1);
    let a = mem_alloc(poolptr, 100, 1);
    let b = mem_alloc(poolptr, 100, 2);
    let c = mem_alloc(poolptr, 100, 3);
    unsafe {
        std::ptr::write_bytes(a as *mut u8, 0xA1, 100);
    }
    unsafe {
        std::ptr::write_bytes(c as *mut u8, 0xC3, 100);
    }
    assert_eq!(mem_free(poolptr, b), 1);
    mem_cleanup(poolptr);
    let c2 = mem_find(poolptr, 3);
    assert_ne!(c2, c);
    assert_eq!(off(base, c2), 224);
    assert_eq!(unsafe { *(c2 as *const u8) }, 0xC3);
    assert_eq!(mem_find(poolptr, 1), a);
    assert_eq!(unsafe { *(a as *const u8) }, 0xA1);
    assert_eq!(mem_avail(poolptr), mem_largest_avail(poolptr));
}

#[test]
fn cleanup_does_not_move_locked_block() {
    let _g = lock();
    reset();
    let mut buf = pool();
    let poolptr = ptr(&buf);
    assert_eq!(mem_init(poolptr, POOL_SIZE), 1);
    let a = mem_alloc(poolptr, 100, 1);
    let b = mem_alloc(poolptr, 100, 2);
    unsafe {
        std::ptr::write_bytes(b as *mut u8, 0xB2, 100);
    }
    mem_lock_block(b);
    assert_eq!(mem_free(poolptr, a), 1);
    mem_cleanup(poolptr);
    assert_eq!(mem_find(poolptr, 2), b);
    assert_eq!(unsafe { *(b as *const u8) }, 0xB2);
    // Locked block fragments the pool: largest chunk is smaller than total free.
    assert!(mem_largest_avail(poolptr) < mem_avail(poolptr));
}

#[test]
fn null_safety() {
    let _g = lock();
    reset();
    let mut buf = pool();
    let poolptr = ptr(&buf);
    assert_eq!(mem_init(poolptr, POOL_SIZE), 1);
    let p = mem_alloc(poolptr, 100, 9);
    assert_eq!(mem_free(poolptr, std::ptr::null_mut()), 0);
    assert_eq!(mem_free(std::ptr::null_mut(), p), 0);
    assert_eq!(mem_get_id(std::ptr::null_mut()), 0);
    mem_reference(std::ptr::null_mut());
    mem_lock_block(std::ptr::null_mut());
    mem_in_use(std::ptr::null_mut());
    assert!(mem_find(std::ptr::null_mut(), 1).is_null());
    assert!(mem_find_oldest(std::ptr::null_mut()).is_null());
    assert!(mem_free_oldest(std::ptr::null_mut()).is_null());
    assert_eq!(mem_pool_size(std::ptr::null_mut()), 0);
    assert_eq!(mem_avail(std::ptr::null_mut()), 0);
    assert_eq!(mem_largest_avail(std::ptr::null_mut()), 0);
    mem_cleanup(std::ptr::null_mut());
}
