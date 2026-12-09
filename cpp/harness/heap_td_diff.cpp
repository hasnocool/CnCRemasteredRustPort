// Differential test: the shipped `TIBERIANDAWN/HEAP.CPP` against the cpp2rust
// translation of the same source.
//
// `FixedHeapClass` owns a buffer and a flag vector; `FixedIHeapClass` adds the
// active-block vector. The two sides have different object sizes (the closure
// vectors are bounded in the extraction), so the harness holds an opaque Rust
// handle and compares state through the members: counts, the block id of every
// returned pointer, the active-vector order, return values, and the bytes of
// the buffers.
//
// The sequence exercises every shipped branch:
//
//   * `Set_Heap(0)` (disabled heap), `Set_Heap` with a zero `Size` (refused),
//     internal allocation, and a caller-supplied buffer (not owned, but still
//     zeroed and used);
//   * `Allocate` in flag order, exhaustion, the first-false reuse after `Free`,
//     `Free` of null/outside/double-freed pointers, `Free_All`, `Clear`, `ID`;
//   * the indexed variant's `Allocate` zeroing each block, the `Free` that
//     returns false on success, the active vector's tail shift, and
//     `Clear`/`Free_All` resetting both halves.
//
// The C++ side is `cpp/extracted/heap_td/heap.cpp` over `heapstub.h` -- the
// exact closure the measurement found.
#include "heap.h"

#include <cstdio>
#include <cstring>
#include <vector>

extern "C" {
	void *cnc_heap_td_fixed_new(int size);
	void cnc_heap_td_fixed_destroy(void *heap);
	int cnc_heap_td_fixed_set_heap(void *heap, int count, void *buffer);
	void *cnc_heap_td_fixed_allocate(void *heap);
	int cnc_heap_td_fixed_free(void *heap, void *pointer);
	void cnc_heap_td_fixed_clear(void *heap);
	int cnc_heap_td_fixed_free_all(void *heap);
	int cnc_heap_td_fixed_id(void *heap, void const *pointer);
	int cnc_heap_td_fixed_count(void *heap);
	int cnc_heap_td_fixed_length(void *heap);
	int cnc_heap_td_fixed_avail(void *heap);

	void *cnc_heap_td_indexed_new(int size);
	void cnc_heap_td_indexed_destroy(void *heap);
	int cnc_heap_td_indexed_set_heap(void *heap, int count, void *buffer);
	void *cnc_heap_td_indexed_allocate(void *heap);
	int cnc_heap_td_indexed_free(void *heap, void *pointer);
	void cnc_heap_td_indexed_clear(void *heap);
	int cnc_heap_td_indexed_free_all(void *heap);
	void *cnc_heap_td_indexed_active_ptr(void *heap, int index);
	int cnc_heap_td_indexed_id(void *heap, void const *pointer);
	int cnc_heap_td_indexed_count(void *heap);
	int cnc_heap_td_indexed_length(void *heap);
	int cnc_heap_td_indexed_avail(void *heap);
}

static int Checks = 0;
static int Failures = 0;
static const char *CurrentStep = "";

static void Check(const char *field, long long cpp_value, long long rust_value)
{
	Checks++;
	if (cpp_value != rust_value) {
		Failures++;
		std::printf("FAIL %s: %s C++=%lld Rust=%lld\n",
			CurrentStep, field, cpp_value, rust_value);
	}
}

static void CompareFixed(FixedHeapClass &cpp, void *rust)
{
	Check("count", cpp.Count(), cnc_heap_td_fixed_count(rust));
	Check("length", cpp.Length(), cnc_heap_td_fixed_length(rust));
	Check("avail", cpp.Avail(), cnc_heap_td_fixed_avail(rust));
}

static void CompareIndexed(FixedIHeapClass &cpp, void *rust)
{
	Check("count", cpp.Count(), cnc_heap_td_indexed_count(rust));
	Check("length", cpp.Length(), cnc_heap_td_indexed_length(rust));
	Check("avail", cpp.Avail(), cnc_heap_td_indexed_avail(rust));
}

static void CompareBlockBytes(void *cpp_block, void *rust_block, int size)
{
	Checks++;
	if (std::memcmp(cpp_block, rust_block, (size_t)size) != 0) {
		Failures++;
		std::printf("FAIL %s: block bytes differ\n", CurrentStep);
	}
}

int main(void)
{
	// --- FixedHeapClass ---------------------------------------------------
	{
		CurrentStep = "fixed fresh";
		FixedHeapClass cpp(8);
		void *rust = cnc_heap_td_fixed_new(8);
		CompareFixed(cpp, rust);
		Check("id(NULL)", cpp.ID(0), cnc_heap_td_fixed_id(rust, 0));

		// A zero block size refuses every heap (`HEAP.CPP:139`).
		CurrentStep = "fixed zero size";
		FixedHeapClass zero(0);
		void *rust_zero = cnc_heap_td_fixed_new(0);
		Check("Set_Heap(4) refused",
			zero.Set_Heap(4, 0), cnc_heap_td_fixed_set_heap(rust_zero, 4, 0));
		CompareFixed(zero, rust_zero);

		// A zero count is accepted and disables the heap (`:145`).
		CurrentStep = "fixed zero count";
		Check("Set_Heap(0)",
			cpp.Set_Heap(0, 0), cnc_heap_td_fixed_set_heap(rust, 0, 0));
		CompareFixed(cpp, rust);
		Check("allocate(null)", cpp.Allocate() == 0,
			cnc_heap_td_fixed_allocate(rust) == 0);

		// Internal allocation: four blocks, zeroed (`:151-163`).
		CurrentStep = "fixed set_heap";
		Check("Set_Heap(4)",
			cpp.Set_Heap(4, 0), cnc_heap_td_fixed_set_heap(rust, 4, 0));
		CompareFixed(cpp, rust);

		void *cpp_blocks[5];
		void *rust_blocks[5];
		for (int i = 0; i < 4; i++) {
			CurrentStep = "fixed allocate";
			cpp_blocks[i] = cpp.Allocate();
			rust_blocks[i] = cnc_heap_td_fixed_allocate(rust);
			Check("block id", cpp.ID(cpp_blocks[i]),
				cnc_heap_td_fixed_id(rust, rust_blocks[i]));
			CompareBlockBytes(cpp_blocks[i], rust_blocks[i], 8);
			CompareFixed(cpp, rust);
		}
		CurrentStep = "fixed exhaustion";
		cpp_blocks[4] = cpp.Allocate();
		rust_blocks[4] = cnc_heap_td_fixed_allocate(rust);
		Check("fifth block is null", cpp_blocks[4] == 0, rust_blocks[4] == 0);
		CompareFixed(cpp, rust);

		// Free: null, outside, a live block, and the double free (`:220-232`).
		CurrentStep = "fixed free null";
		Check("free(NULL)", cpp.Free(0), cnc_heap_td_fixed_free(rust, 0));
		CurrentStep = "fixed free outside";
		Check("free(outside)",
			cpp.Free((char *)cpp_blocks[0] + 1000),
			cnc_heap_td_fixed_free(rust, (char *)rust_blocks[0] + 1000));
		CurrentStep = "fixed free live";
		Check("free(block 1)",
			cpp.Free(cpp_blocks[1]), cnc_heap_td_fixed_free(rust, rust_blocks[1]));
		CompareFixed(cpp, rust);
		CurrentStep = "fixed free twice";
		Check("free(block 1) again",
			cpp.Free(cpp_blocks[1]), cnc_heap_td_fixed_free(rust, rust_blocks[1]));
		CompareFixed(cpp, rust);

		// First false flag reuse (`:190-195`).
		CurrentStep = "fixed reuse";
		cpp_blocks[1] = cpp.Allocate();
		rust_blocks[1] = cnc_heap_td_fixed_allocate(rust);
		Check("reused block id", cpp.ID(cpp_blocks[1]),
			cnc_heap_td_fixed_id(rust, rust_blocks[1]));
		CompareFixed(cpp, rust);

		// Free_All resets the count and the flags (`:311-313`).
		CurrentStep = "fixed free_all";
		Check("Free_All", cpp.Free_All(), cnc_heap_td_fixed_free_all(rust));
		CompareFixed(cpp, rust);
		cpp_blocks[0] = cpp.Allocate();
		rust_blocks[0] = cnc_heap_td_fixed_allocate(rust);
		Check("post Free_All allocate id", cpp.ID(cpp_blocks[0]),
			cnc_heap_td_fixed_id(rust, rust_blocks[0]));
		CompareFixed(cpp, rust);

		// Clear frees the internal buffer (`:283-290`) and resets.
		CurrentStep = "fixed clear";
		cpp.Clear();
		cnc_heap_td_fixed_clear(rust);
		CompareFixed(cpp, rust);

		cnc_heap_td_fixed_destroy(rust);
		cnc_heap_td_fixed_destroy(rust_zero);
	}

	// Caller-supplied buffers: used (`:160`), zeroed (`:163`), never freed
	// (`:283`).
	{
		CurrentStep = "fixed external buffer";
		std::vector<unsigned char> cpp_buffer(4 * 8, 0x5a);
		std::vector<unsigned char> rust_buffer(4 * 8, 0x5a);
		FixedHeapClass cpp(8);
		void *rust = cnc_heap_td_fixed_new(8);
		Check("Set_Heap(external)",
			cpp.Set_Heap(4, cpp_buffer.data()),
			cnc_heap_td_fixed_set_heap(rust, 4, rust_buffer.data()));
		CompareFixed(cpp, rust);
		Checks++;
		if (cpp_buffer != rust_buffer) {
			Failures++;
			std::printf("FAIL %s: zeroed buffers differ\n", CurrentStep);
		}

		void *cpp_block = cpp.Allocate();
		void *rust_block = cnc_heap_td_fixed_allocate(rust);
		Check("external block id", cpp.ID(cpp_block),
			cnc_heap_td_fixed_id(rust, rust_block));
		std::memset(cpp_block, 0x11, 8);
		std::memset(rust_block, 0x11, 8);
		Checks++;
		if (cpp_buffer != rust_buffer) {
			Failures++;
			std::printf("FAIL %s: blocks are not the caller's memory\n",
				CurrentStep);
		}

		CurrentStep = "fixed external clear";
		cpp.Clear();
		cnc_heap_td_fixed_clear(rust);
		CompareFixed(cpp, rust);
		// The caller's buffers are untouched (0x5a was overwritten by the
		// memset and the block write, so only length and first byte matter).
		Check("caller buffer length", (long long)cpp_buffer.size(),
			(long long)rust_buffer.size());
		Check("caller buffer[0]", cpp_buffer[0], rust_buffer[0]);
		cnc_heap_td_fixed_destroy(rust);
	}

	// --- FixedIHeapClass --------------------------------------------------
	{
		CurrentStep = "indexed fresh";
		FixedIHeapClass cpp(8);
		void *rust = cnc_heap_td_indexed_new(8);
		CompareIndexed(cpp, rust);
		Check("id(NULL)", cpp.ID(0), cnc_heap_td_indexed_id(rust, 0));

		CurrentStep = "indexed zero count";
		Check("Set_Heap(0)",
			cpp.Set_Heap(0, 0), cnc_heap_td_indexed_set_heap(rust, 0, 0));
		CompareIndexed(cpp, rust);
		Check("allocate(null)", cpp.Allocate() == 0,
			cnc_heap_td_indexed_allocate(rust) == 0);

		CurrentStep = "indexed set_heap";
		Check("Set_Heap(4)",
			cpp.Set_Heap(4, 0), cnc_heap_td_indexed_set_heap(rust, 4, 0));
		CompareIndexed(cpp, rust);

		void *cpp_blocks[4];
		void *rust_blocks[4];
		for (int i = 0; i < 3; i++) {
			CurrentStep = "indexed allocate";
			cpp_blocks[i] = cpp.Allocate();
			rust_blocks[i] = cnc_heap_td_indexed_allocate(rust);
			Check("block id", cpp.ID(cpp_blocks[i]),
				cnc_heap_td_indexed_id(rust, rust_blocks[i]));
			// `:365` zeroes the block on allocation.
			CompareBlockBytes(cpp_blocks[i], rust_blocks[i], 8);
			CompareIndexed(cpp, rust);
		}
		// The active vector is in allocation order (`:364`).
		for (int i = 0; i < 3; i++) {
			CurrentStep = "indexed active order";
			void *cpp_ptr = cpp.Active_Ptr(i);
			void *rust_ptr = cnc_heap_td_indexed_active_ptr(rust, i);
			Check("Active_Ptr id", cpp.ID(cpp_ptr),
				cnc_heap_td_indexed_id(rust, rust_ptr));
			Check("Active_Ptr == allocated block",
				cpp_ptr == cpp_blocks[i], rust_ptr == rust_blocks[i]);
		}

		// Dirty a block, free it, reallocate: the block is zeroed again.
		CurrentStep = "indexed reuse";
		std::memset(cpp_blocks[1], 0x77, 8);
		std::memset(rust_blocks[1], 0x77, 8);
		Check("free(block 1) returns false",
			cpp.Free(cpp_blocks[1]), cnc_heap_td_indexed_free(rust, rust_blocks[1]));
		CompareIndexed(cpp, rust);
		cpp_blocks[1] = cpp.Allocate();
		rust_blocks[1] = cnc_heap_td_indexed_allocate(rust);
		Check("reused block id", cpp.ID(cpp_blocks[1]),
			cnc_heap_td_indexed_id(rust, rust_blocks[1]));
		CompareBlockBytes(cpp_blocks[1], rust_blocks[1], 8);

		// The active vector shifted the freed slot out and the new block in
		// (`VECTOR.H:663-684`, `HEAP.CPP:390`).
		for (int i = 0; i < 3; i++) {
			CurrentStep = "indexed active after free";
			Check("Active_Ptr id", cpp.ID(cpp.Active_Ptr(i)),
				cnc_heap_td_indexed_id(rust, cnc_heap_td_indexed_active_ptr(rust, i)));
		}

		CurrentStep = "indexed free_all";
		Check("Free_All", cpp.Free_All(), cnc_heap_td_indexed_free_all(rust));
		CompareIndexed(cpp, rust);

		CurrentStep = "indexed clear";
		cpp.Clear();
		cnc_heap_td_indexed_clear(rust);
		CompareIndexed(cpp, rust);
		Check("allocate after clear", cpp.Allocate() == 0,
			cnc_heap_td_indexed_allocate(rust) == 0);

		cnc_heap_td_indexed_destroy(rust);
	}

	std::printf("%s: %d checks, %d failures\n",
		Failures == 0 ? "all ok" : "FAILED", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
