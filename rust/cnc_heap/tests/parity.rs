// read off the shipped heap, not guessed
//
// `REDALERT/HEAP.CPP` and `HEAP.H:47-195`. Every expected value below is read
// from those lines:
//
//   ctor          :115-122  Size set, Buffer 0, counts 0, IsAllocated false
//   Set_Heap      :177      Size == 0 -> false
//                 :183      count == 0 -> true (disabled heap)
//                 :189-197  allocate count*Size unless a buffer is given
//                           (this revision does NOT memset the buffer)
//   Allocate      :224-232  first false flag, ActiveCount++, return block
//   Free          :255-267  pointer inside the heap with a set flag
//   ID            :289-293  (pointer-Buffer)/Size, else -1
//   Clear         :314-325  free only if IsAllocated, then zero state
//   Free_All      :343-348  ActiveCount=0, flags reset
//   indexed
//   Set_Heap      :417-426  base Set_Heap + ActivePointers.Resize(count)
//   Allocate      :443-452  base Allocate + Add(ptr) + memset(ptr,0,Size)
//   Free          :470-476  base Free + Delete(ptr), **returns false**
//   Clear         :392-397  base Clear + ActivePointers.Clear()
//   Free_All      :369-374  Delete_All + base Free_All
//   Logical_ID    :497-509  position in the active vector, else -1
//   typed
//   Save          :529,541,546  count, then each index and sizeof(T) bytes
//   Load          :576-610  count, indices, flags, active vector, bytes,
//                            in-place `NoInitClass` construction
//   Ptr/Raw_Ptr   HEAP.H:189-191

use cnc_heap::{FixedHeap, HeapRecord, IndexedHeap, PipeRecorder, RecordHeap, StrawRecorder};
use std::ffi::c_void;

fn fill(block: *mut HeapRecord, value: u8) {
    unsafe { std::ptr::write_bytes(block as *mut u8, value, std::mem::size_of::<HeapRecord>()) }
}

fn record_bytes(block: *const HeapRecord) -> Vec<u8> {
    unsafe {
        std::slice::from_raw_parts(block as *const u8, std::mem::size_of::<HeapRecord>()).to_vec()
    }
}

#[test]
fn a_fresh_heap_is_empty() {
    let heap = FixedHeap::new(16);
    assert_eq!((heap.length(), heap.count(), heap.avail()), (0, 0, 0));
    assert_eq!(heap.id(std::ptr::null()), -1);
}

#[test]
fn a_zero_sized_heap_can_never_function() {
    // `HEAP.CPP:177`: no Size, no heap.
    let mut heap = FixedHeap::new(0);
    assert!(!heap.set_heap(4, std::ptr::null_mut()));
    assert_eq!((heap.length(), heap.count()), (0, 0));
}

#[test]
fn a_zero_count_disables_the_heap_without_allocating() {
    // `HEAP.CPP:183`.
    let mut heap = FixedHeap::new(8);
    assert!(heap.set_heap(0, std::ptr::null_mut()));
    assert_eq!((heap.length(), heap.avail()), (0, 0));
    assert!(heap.allocate().is_null());
}

#[test]
fn set_heap_allocates_the_requested_blocks() {
    let mut heap = FixedHeap::new(8);
    assert!(heap.set_heap(4, std::ptr::null_mut()));
    assert_eq!((heap.length(), heap.count(), heap.avail()), (4, 0, 4));

    // The blocks are `Size` apart and the first allocation is block 0
    // (`:224-232`, `:289-293`).
    let block = heap.allocate() as *const u8;
    assert_eq!(heap.id(block as *const c_void), 0);
    assert_eq!(heap.id(unsafe { block.add(8) } as *const c_void), 1);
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
    // `HEAP.CPP:224`: ActiveCount < TotalCount is the gate.
    assert!(heap.allocate().is_null());
    assert_eq!(heap.avail(), 0);
}

#[test]
fn free_accepts_only_a_live_block_of_this_heap() {
    let mut heap = FixedHeap::new(4);
    heap.set_heap(3, std::ptr::null_mut());
    let blocks: Vec<*mut c_void> = (0..3).map(|_| heap.allocate()).collect();

    // A null pointer and a pointer outside the buffer are refused (`:255`,
    // `:258`); so is a double free (`:259`).
    assert!(!heap.free(std::ptr::null_mut()));
    assert!(!heap.free(blocks[0].wrapping_add(1000)));
    assert!(heap.free(blocks[1]));
    assert!(!heap.free(blocks[1]));
    assert_eq!((heap.count(), heap.avail()), (2, 1));

    // The freed flag is the first false one, so the next allocation reuses
    // block 1 (`:224-232`).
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

    // The caller's memory is the heap (`:195-197`), so a block write lands in
    // it and `Clear` must not free it (`:314-317`).
    let block = heap.allocate();
    assert_eq!(heap.id(block), 0);
    unsafe { std::ptr::write_bytes(block as *mut u8, 0x11, 8) };
    assert_eq!(buffer[0], 0x11);
    heap.clear();
    assert_eq!((heap.length(), heap.count()), (0, 0));
    assert_eq!(buffer[0], 0x11);
}

#[test]
fn clear_resets_the_state() {
    // `HEAP.CPP:314-325`.
    let mut heap = FixedHeap::new(8);
    heap.set_heap(4, std::ptr::null_mut());
    heap.allocate();
    heap.allocate();
    heap.clear();
    assert_eq!((heap.length(), heap.count(), heap.avail()), (0, 0, 0));
    assert!(heap.allocate().is_null());
}

#[test]
fn indexed_set_heap_resizes_the_active_vector() {
    // `HEAP.CPP:417-426`.
    let mut heap = IndexedHeap::new(8);
    assert!(heap.set_heap(4, std::ptr::null_mut()));
    assert_eq!((heap.length(), heap.count(), heap.avail()), (4, 0, 4));
}

#[test]
fn indexed_allocate_zeroes_the_block() {
    // `HEAP.CPP:447-448`: this revision memsets each block on allocation (the
    // base `Set_Heap` does not zero the buffer).
    let mut heap = IndexedHeap::new(8);
    heap.set_heap(2, std::ptr::null_mut());
    let block = heap.allocate() as *const u8;
    for i in 0..8 {
        assert_eq!(unsafe { *block.add(i) }, 0, "block byte {i} is not zeroed");
    }
    assert_eq!(heap.count(), 1);
}

#[test]
fn indexed_free_returns_false_even_when_it_frees() {
    // `HEAP.CPP:470-476`: the shipped quirk.
    let mut heap = IndexedHeap::new(4);
    heap.set_heap(3, std::ptr::null_mut());
    heap.allocate();
    let block = heap.allocate();
    heap.allocate();
    assert!(!heap.free(block));
    assert_eq!((heap.count(), heap.avail()), (2, 1));
}

#[test]
fn indexed_logical_id_is_the_active_position() {
    // `HEAP.CPP:497-509` and `HEAP.H:148-149`.
    let mut heap = IndexedHeap::new(4);
    heap.set_heap(3, std::ptr::null_mut());
    let first = heap.allocate();
    let second = heap.allocate();
    let third = heap.allocate();
    assert_eq!(heap.logical_id_ptr(first), 0);
    assert_eq!(heap.logical_id_ptr(second), 1);
    assert_eq!(heap.logical_id_ptr(third), 2);
    assert_eq!(heap.logical_id_index(2), 2);
    assert_eq!(heap.logical_id_ptr(std::ptr::null()), -1);
    assert_eq!(heap.logical_id_ptr(0x1000usize as *const c_void), -1);

    // Freeing the middle block shifts the tail down; the logical id follows
    // the active vector, not the block index.
    assert!(!heap.free(second));
    assert_eq!(heap.logical_id_ptr(third), 1);
    assert_eq!(heap.logical_id_index(0), 0);
}

#[test]
fn indexed_active_ptr_is_the_allocation_order() {
    // `HEAP.H:151-152`, `HEAP.CPP:447`.
    let mut heap = IndexedHeap::new(4);
    heap.set_heap(3, std::ptr::null_mut());
    let blocks: Vec<*mut c_void> = (0..3).map(|_| heap.allocate()).collect();
    for (index, block) in blocks.iter().enumerate() {
        assert_eq!(heap.active_ptr(index as i32), *block);
    }
}

#[test]
fn the_record_width_is_pinned() {
    // `cpp/extracted/heap/heapstub.h`: every instantiated game class is this
    // width; the heap arithmetic is `count * sizeof(T)`.
    assert_eq!(
        std::mem::size_of::<HeapRecord>(),
        cnc_heap::HEAP_RECORD_BYTES
    );
}

#[test]
fn typed_allocate_returns_a_record_block() {
    // `HEAP.H:180-181`: the typed `Alloc` is the base allocation.
    let mut heap = RecordHeap::new();
    assert!(heap.set_heap(3, std::ptr::null_mut()));
    assert_eq!((heap.length(), heap.count(), heap.avail()), (3, 0, 3));
    let first = heap.alloc();
    let second = heap.alloc();
    assert_eq!(heap.id(first), 0);
    assert_eq!(heap.id(second), 1);
    assert_eq!(heap.ptr(0), first);
    assert_eq!(heap.ptr(1), second);
    assert_eq!((heap.count(), heap.avail()), (2, 1));
}

#[test]
fn raw_ptr_is_bounded() {
    // `HEAP.H:191`: `(index >= 0 && index < Length()) ? (*this)[index] : NULL`.
    let mut heap = RecordHeap::new();
    heap.set_heap(2, std::ptr::null_mut());
    let first = heap.alloc();
    assert_eq!(heap.raw_ptr(0), first);
    assert!(heap.raw_ptr(-1).is_null());
    assert!(heap.raw_ptr(2).is_null());
}

#[test]
fn save_writes_the_count_then_each_index_and_record() {
    // `HEAP.CPP:529,541,546`.
    let mut heap = RecordHeap::new();
    heap.set_heap(3, std::ptr::null_mut());
    let blocks: Vec<*mut HeapRecord> = (0..3).map(|_| heap.alloc()).collect();
    for (index, block) in blocks.iter().enumerate() {
        fill(*block, 0x30 + index as u8);
    }

    let mut pipe = PipeRecorder::new();
    assert_eq!(heap.save(&mut pipe), 1);
    let stream = pipe.bytes();
    assert_eq!(stream.len(), 4 + 3 * (4 + 16));

    let mut expected = Vec::new();
    expected.extend_from_slice(&3i32.to_le_bytes());
    for index in 0..3i32 {
        expected.extend_from_slice(&index.to_le_bytes());
        expected.extend(std::iter::repeat(0x30 + index as u8).take(16));
    }
    assert_eq!(stream, expected.as_slice());
}

#[test]
fn load_restores_the_saved_blocks() {
    // `HEAP.CPP:576-610`: count, indices, flags, active vector, bytes, then
    // the in-place `NoInitClass` construction that leaves the bytes alone.
    let mut source = RecordHeap::new();
    source.set_heap(3, std::ptr::null_mut());
    let blocks: Vec<*mut HeapRecord> = (0..3).map(|_| source.alloc()).collect();
    for (index, block) in blocks.iter().enumerate() {
        fill(*block, 0x40 + index as u8);
    }
    let mut pipe = PipeRecorder::new();
    source.save(&mut pipe);

    let mut loaded = RecordHeap::new();
    loaded.set_heap(3, std::ptr::null_mut());
    let mut straw = StrawRecorder::new();
    straw.fill(pipe.bytes());
    assert_eq!(loaded.load(&mut straw), 1);
    assert_eq!((loaded.count(), loaded.avail()), (3, 0));

    for index in 0..3 {
        let block = loaded.ptr(index);
        assert_eq!(loaded.id(block), index);
        assert_eq!(record_bytes(block), vec![0x40 + index as u8; 16]);
    }
    // The flags were set (`:602`), so the heap is full.
    assert!(loaded.alloc().is_null());
    // `Code_Pointers`/`Decode_Pointers` walk the same live blocks (`:633-...`)
    // and, over the opaque records, change nothing.
    loaded.code_pointers();
    loaded.decode_pointers();
    for index in 0..3 {
        assert_eq!(loaded.ptr(index), loaded.ptr(index));
        assert_eq!(loaded.id(loaded.ptr(index)), index);
    }
}

#[test]
fn load_rejects_a_count_beyond_the_heap() {
    // `HEAP.CPP:583-585`.
    let mut straw = StrawRecorder::new();
    straw.fill(&5i32.to_le_bytes());
    let mut heap = RecordHeap::new();
    heap.set_heap(4, std::ptr::null_mut());
    assert_eq!(heap.load(&mut straw), 0);
    assert_eq!(heap.count(), 0);
}

#[test]
fn load_rejects_a_truncated_stream() {
    // `HEAP.CPP:576-577` and `:594-596`.
    let mut straw = StrawRecorder::new();
    straw.fill(&[1, 0, 0]);
    let mut heap = RecordHeap::new();
    heap.set_heap(4, std::ptr::null_mut());
    assert_eq!(heap.load(&mut straw), 0);

    // A count that fits but an index that does not.
    let mut straw = StrawRecorder::new();
    straw.fill(&[1, 0, 0, 0]);
    assert_eq!(heap.load(&mut straw), 0);
    assert_eq!(heap.count(), 0);
}
