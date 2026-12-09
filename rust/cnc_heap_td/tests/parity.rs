// read off the shipped heap, not guessed
//
// `TIBERIANDAWN/HEAP.CPP` and `HEAP.H:47-157`. Every expected value below is
// read from those lines:
//
//   ctor          :77-84    Size set, Buffer 0, counts 0, IsAllocated false
//   Set_Heap      :139      Size == 0 -> false
//                 :145      count == 0 -> true (disabled heap)
//                 :151-159 allocate count*Size unless a buffer is given
//                 :163      memset(Buffer, 0, count*Size)
//   Allocate      :189-197  first false flag, ActiveCount++, return block
//   Free          :220-232  pointer inside the heap with a set flag
//   ID            :255-257  (pointer-Buffer)/Size, else -1
//   Clear         :283-290  free only if IsAllocated, then zero state
//   Free_All      :311-313  ActiveCount=0, flags reset
//   indexed
//   Set_Heap      :349-357  base Set_Heap + ActivePointers.Resize(count)
//   Allocate      :360-368  base Allocate + Add(ptr) + memset(ptr,0,Size)
//   Free          :387-393  base Free + Delete(ptr), **returns false**
//   Clear         :342-346  base Clear + ActivePointers.Clear()
//   Free_All      :335-339  Delete_All + base Free_All

use cnc_heap_td::{FixedHeap, IndexedHeap};
use std::ffi::c_void;

#[test]
fn a_fresh_heap_is_empty() {
    let heap = FixedHeap::new(16);
    assert_eq!((heap.length(), heap.count(), heap.avail()), (0, 0, 0));
}

#[test]
fn a_zero_sized_heap_can_never_function() {
    // `HEAP.CPP:139`: no Size, no heap.
    let mut heap = FixedHeap::new(0);
    assert!(!heap.set_heap(4, std::ptr::null_mut()));
    assert_eq!((heap.length(), heap.count()), (0, 0));
}

#[test]
fn a_zero_count_disables_the_heap_without_allocating() {
    // `HEAP.CPP:145`.
    let mut heap = FixedHeap::new(8);
    assert!(heap.set_heap(0, std::ptr::null_mut()));
    assert_eq!((heap.length(), heap.avail()), (0, 0));
    assert!(heap.allocate().is_null());
}

#[test]
fn set_heap_allocates_and_zeroes_the_blocks() {
    let mut heap = FixedHeap::new(8);
    assert!(heap.set_heap(4, std::ptr::null_mut()));
    assert_eq!((heap.length(), heap.count(), heap.avail()), (4, 0, 4));

    // `HEAP.CPP:163` zeroes the whole buffer; the first allocation lands on
    // block 0 (the first false flag, `:190`).
    let block = heap.allocate() as *const u8;
    assert_eq!(heap.id(block as *const c_void), 0);
    for i in 0..8 {
        assert_eq!(unsafe { *block.add(i) }, 0, "block byte {i} is not zeroed");
    }
    unsafe { (block as *mut u8).write_bytes(0xab, 8) };
    assert_eq!((heap.count(), heap.avail()), (1, 3));
}

#[test]
fn allocation_walks_the_blocks_in_flag_order() {
    let mut heap = FixedHeap::new(4);
    heap.set_heap(3, std::ptr::null_mut());
    for expected in 0..3 {
        let block = heap.allocate();
        assert!(!block.is_null());
        assert_eq!(heap.id(block), expected);
    }
    // `HEAP.CPP:189`: ActiveCount < TotalCount is the gate.
    assert!(heap.allocate().is_null());
    assert_eq!(heap.avail(), 0);
}

#[test]
fn free_accepts_only_a_live_block_of_this_heap() {
    let mut heap = FixedHeap::new(4);
    heap.set_heap(3, std::ptr::null_mut());
    let blocks: Vec<*mut c_void> = (0..3).map(|_| heap.allocate()).collect();

    // A null pointer and a pointer outside the buffer are refused (`:220`,
    // `:223`); so is a double free (`:224`).
    assert!(!heap.free(std::ptr::null_mut()));
    assert!(!heap.free(blocks[0].wrapping_add(1000)));
    assert!(heap.free(blocks[1]));
    assert!(!heap.free(blocks[1]));
    assert_eq!((heap.count(), heap.avail()), (2, 1));

    // The freed flag is the first false one, so the next allocation reuses
    // block 1 (`:190-195`).
    let reused = heap.allocate();
    assert_eq!(heap.id(reused), 1);
}

#[test]
fn free_all_resets_the_count_and_the_flags() {
    let mut heap = FixedHeap::new(4);
    heap.set_heap(3, std::ptr::null_mut());
    for _ in 0..3 {
        heap.allocate();
    }
    assert!(heap.free_all());
    assert_eq!((heap.count(), heap.avail()), (0, 3));
    let block = heap.allocate();
    assert_eq!(heap.id(block), 0);
}

#[test]
fn an_external_buffer_is_used_and_not_owned() {
    let mut buffer = vec![0x5a_u8; 4 * 8];
    let mut heap = FixedHeap::new(8);
    assert!(heap.set_heap(4, buffer.as_mut_ptr() as *mut c_void));
    assert_eq!((heap.length(), heap.avail()), (4, 4));

    // `HEAP.CPP:163` memsets even an external buffer.
    assert!(buffer.iter().all(|b| *b == 0));

    let block = heap.allocate() as *mut u8;
    assert_eq!(heap.id(block as *const c_void), 0);
    unsafe { *block = 0x11 };
    assert_eq!(buffer[0], 0x11, "the block is the caller's memory");

    // Clearing must not free a buffer it did not allocate (`:283`): the
    // caller's Vec is still valid and unchanged.
    heap.clear();
    assert_eq!(buffer[0], 0x11);
    assert_eq!(buffer.len(), 32);
}

#[test]
fn id_reports_minus_one_for_bad_pointers() {
    let heap = FixedHeap::new(8);
    assert_eq!(heap.id(std::ptr::null()), -1);

    let mut zero = FixedHeap::new(0);
    assert!(!zero.set_heap(2, std::ptr::null_mut()));
    let mut storage = [0u8; 8];
    assert_eq!(zero.id(storage.as_mut_ptr() as *const c_void), -1);
}

#[test]
fn the_indexed_heap_tracks_active_blocks() {
    let mut heap = IndexedHeap::new(8);
    assert!(heap.set_heap(4, std::ptr::null_mut()));
    assert_eq!((heap.length(), heap.avail()), (4, 4));

    let a = heap.allocate();
    let b = heap.allocate();
    assert_eq!((heap.id(a), heap.id(b)), (0, 1));
    assert_eq!((heap.count(), heap.avail()), (2, 2));

    // `ActivePointers` is in allocation order (`:364`).
    assert_eq!(heap.active_ptr(0), a);
    assert_eq!(heap.active_ptr(1), b);
}

#[test]
fn the_indexed_allocation_zeroes_the_block() {
    // `HEAP.CPP:365`: memset(ptr, 0, Size).
    let mut buffer = vec![0xab_u8; 3 * 6];
    let mut heap = IndexedHeap::new(6);
    heap.set_heap(3, buffer.as_mut_ptr() as *mut c_void);
    // Set_Heap itself memsets the heap (`:163`), so dirty it again first.
    for byte in buffer.iter_mut() {
        *byte = 0xab;
    }
    let block = heap.allocate() as *mut u8;
    for i in 0..6 {
        assert_eq!(unsafe { *block.add(i) }, 0, "byte {i} is not zeroed");
    }
    assert_eq!(buffer[6], 0xab, "the next block is untouched");
}

#[test]
fn the_indexed_free_frees_but_returns_false() {
    // `HEAP.CPP:387-393`: the shipped return value is false on success.
    let mut heap = IndexedHeap::new(8);
    heap.set_heap(4, std::ptr::null_mut());
    let a = heap.allocate();
    let b = heap.allocate();
    let c = heap.allocate();
    assert_eq!((heap.count(), heap.avail()), (3, 1));

    assert!(!heap.free(b));
    assert_eq!((heap.count(), heap.avail()), (2, 2));
    // The active vector shifts the tail down (`VECTOR.H:663-684`).
    assert_eq!(heap.active_ptr(0), a);
    assert_eq!(heap.active_ptr(1), c);

    assert!(!heap.free(std::ptr::null_mut()));
}

#[test]
fn the_indexed_free_all_clears_the_active_vector() {
    let mut heap = IndexedHeap::new(8);
    heap.set_heap(3, std::ptr::null_mut());
    heap.allocate();
    heap.allocate();
    assert!(heap.free_all());
    // `HEAP.CPP:337` calls `Delete_All`, which only zeroes the active count
    // (`VECTOR.H:150`); the stale slot is shipped behaviour.
    assert_eq!((heap.count(), heap.avail()), (0, 3));
}

#[test]
fn the_indexed_clear_resets_both_halves() {
    let mut heap = IndexedHeap::new(8);
    heap.set_heap(3, std::ptr::null_mut());
    heap.allocate();
    heap.clear();
    assert_eq!((heap.length(), heap.count(), heap.avail()), (0, 0, 0));
    assert!(heap.allocate().is_null());
}
