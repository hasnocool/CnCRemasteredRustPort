// Differential test: the shipped `REDALERT/HEAP.CPP` against the cpp2rust
// translation of the same source.
//
// `FixedHeapClass` owns a buffer and a flag vector; `FixedIHeapClass` adds the
// active-block vector and the logical-id lookup; `TFixedIHeapClass` adds the
// typed save/load interface. The two sides have different object sizes (the
// closure vectors are bounded in the extraction), so the harness holds an
// opaque Rust handle and compares state through the members: counts, the block
// id of every returned pointer, the active-vector order, return values, the
// recorded save stream, and the bytes of the loaded records.
//
// The sequence exercises every shipped branch:
//
//   * `Set_Heap(0)` (disabled heap), `Set_Heap` with a zero `Size` (refused),
//     internal allocation, and a caller-supplied buffer (not owned);
//   * `Allocate` in flag order, exhaustion, the first-false reuse after `Free`,
//     `Free` of null/outside/double-freed pointers, `Free_All`, `Clear`, `ID`,
//     and the block stride through `operator[]`;
//   * the indexed variant's `Allocate` zeroing each block, the `Free` that
//     returns false on success, the active vector's tail shift, `Logical_ID`
//     over the active vector, and `Clear`/`Free_All` resetting both halves;
//   * the typed heap's `Alloc`/`Ptr`/`Raw_Ptr` bounds, `Save` (count, index,
//     record bytes), and `Load` (count, indices, flags, active vector, bytes,
//     in-place tag construction), including both refusal branches.
//
// This revision does **not** zero the buffer in `FixedHeapClass::Set_Heap`
// (compare the TD twin), so block bytes are compared only where the shipped
// code writes them: after `FixedIHeapClass::Allocate`'s `memset`, and after a
// `Load`.
//
// The C++ side is `cpp/extracted/heap/heap.cpp` over `heapstub.h` -- the exact
// closure the measurement found, with every instantiated game class flattened
// to the pinned opaque width.
#include "heap.h"

#include <cstdio>
#include <cstring>
#include <vector>

extern "C" {
	void *cnc_heap_fixed_new(int size);
	void cnc_heap_fixed_destroy(void *heap);
	int cnc_heap_fixed_set_heap(void *heap, int count, void *buffer);
	void *cnc_heap_fixed_allocate(void *heap);
	int cnc_heap_fixed_free(void *heap, void *pointer);
	void cnc_heap_fixed_clear(void *heap);
	int cnc_heap_fixed_free_all(void *heap);
	int cnc_heap_fixed_id(void *heap, void const *pointer);
	void *cnc_heap_fixed_block(void *heap, int index);
	int cnc_heap_fixed_count(void *heap);
	int cnc_heap_fixed_length(void *heap);
	int cnc_heap_fixed_avail(void *heap);

	void *cnc_heap_indexed_new(int size);
	void cnc_heap_indexed_destroy(void *heap);
	int cnc_heap_indexed_set_heap(void *heap, int count, void *buffer);
	void *cnc_heap_indexed_allocate(void *heap);
	int cnc_heap_indexed_free(void *heap, void *pointer);
	void cnc_heap_indexed_clear(void *heap);
	int cnc_heap_indexed_free_all(void *heap);
	void *cnc_heap_indexed_active_ptr(void *heap, int index);
	int cnc_heap_indexed_logical_id_ptr(void *heap, void const *pointer);
	int cnc_heap_indexed_logical_id_index(void *heap, int index);
	int cnc_heap_indexed_id(void *heap, void const *pointer);
	int cnc_heap_indexed_count(void *heap);
	int cnc_heap_indexed_length(void *heap);
	int cnc_heap_indexed_avail(void *heap);

	int cnc_heap_record_size(void);
	void *cnc_heap_record_new(void);
	void cnc_heap_record_destroy(void *heap);
	int cnc_heap_record_set_heap(void *heap, int count, void *buffer);
	void *cnc_heap_record_alloc(void *heap);
	int cnc_heap_record_free(void *heap, void *pointer);
	void cnc_heap_record_clear(void *heap);
	int cnc_heap_record_free_all(void *heap);
	void *cnc_heap_record_ptr(void *heap, int index);
	void *cnc_heap_record_raw_ptr(void *heap, int index);
	int cnc_heap_record_logical_id_ptr(void *heap, void const *pointer);
	int cnc_heap_record_logical_id_index(void *heap, int index);
	int cnc_heap_record_id(void *heap, void const *pointer);
	int cnc_heap_record_save(void *heap, void *pipe);
	int cnc_heap_record_load(void *heap, void *straw);
	void cnc_heap_record_code_pointers(void *heap);
	void cnc_heap_record_decode_pointers(void *heap);
	int cnc_heap_record_count(void *heap);
	int cnc_heap_record_length(void *heap);
	int cnc_heap_record_avail(void *heap);
	void cnc_heap_record_fill(void *block, int value, int count);
	int cnc_heap_record_byte(void const *block, int offset);

	void *cnc_heap_pipe_new(void);
	void cnc_heap_pipe_destroy(void *pipe);
	void cnc_heap_pipe_reset(void *pipe);
	int cnc_heap_pipe_length(void *pipe);
	unsigned char const *cnc_heap_pipe_bytes(void *pipe);

	void *cnc_heap_straw_new(void);
	void cnc_heap_straw_destroy(void *straw);
	void cnc_heap_straw_fill(void *straw, unsigned char const *source, int length);
	int cnc_heap_straw_offset(void *straw);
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

static void CheckBytes(const char *field, void const *cpp_bytes,
	void const *rust_bytes, int size)
{
	Checks++;
	if (std::memcmp(cpp_bytes, rust_bytes, (size_t)size) != 0) {
		Failures++;
		std::printf("FAIL %s: %s differ\n", CurrentStep, field);
	}
}

static void CompareFixed(FixedHeapClass &cpp, void *rust)
{
	Check("count", cpp.Count(), cnc_heap_fixed_count(rust));
	Check("length", cpp.Length(), cnc_heap_fixed_length(rust));
	Check("avail", cpp.Avail(), cnc_heap_fixed_avail(rust));
}

static void CompareIndexed(FixedIHeapClass &cpp, void *rust)
{
	Check("count", cpp.Count(), cnc_heap_indexed_count(rust));
	Check("length", cpp.Length(), cnc_heap_indexed_length(rust));
	Check("avail", cpp.Avail(), cnc_heap_indexed_avail(rust));
}

static void CompareRecord(TFixedIHeapClass<AircraftClass> &cpp, void *rust)
{
	Check("count", cpp.Count(), cnc_heap_record_count(rust));
	Check("length", cpp.Length(), cnc_heap_record_length(rust));
	Check("avail", cpp.Avail(), cnc_heap_record_avail(rust));
}

int main(void)
{
	// The pinned opaque record width: every instantiated game class has it,
	// and it is the heap's block size.
	CurrentStep = "record width";
	Check("sizeof(AircraftClass)", (long long)sizeof(AircraftClass),
		cnc_heap_record_size());

	// --- FixedHeapClass ---------------------------------------------------
	{
		CurrentStep = "fixed fresh";
		FixedHeapClass cpp(8);
		void *rust = cnc_heap_fixed_new(8);
		CompareFixed(cpp, rust);
		Check("id(NULL)", cpp.ID(0), cnc_heap_fixed_id(rust, 0));

		// A zero block size refuses every heap (`HEAP.CPP:177`).
		CurrentStep = "fixed zero size";
		FixedHeapClass zero(0);
		void *rust_zero = cnc_heap_fixed_new(0);
		Check("Set_Heap(4) refused",
			zero.Set_Heap(4, 0), cnc_heap_fixed_set_heap(rust_zero, 4, 0));
		CompareFixed(zero, rust_zero);

		// A zero count is accepted and disables the heap (`:183`).
		CurrentStep = "fixed zero count";
		Check("Set_Heap(0)",
			cpp.Set_Heap(0, 0), cnc_heap_fixed_set_heap(rust, 0, 0));
		CompareFixed(cpp, rust);
		Check("allocate(null)", cpp.Allocate() == 0,
			cnc_heap_fixed_allocate(rust) == 0);

		// Internal allocation: four blocks (`:189-197`).
		CurrentStep = "fixed set_heap";
		Check("Set_Heap(4)",
			cpp.Set_Heap(4, 0), cnc_heap_fixed_set_heap(rust, 4, 0));
		CompareFixed(cpp, rust);

		void *cpp_blocks[5];
		void *rust_blocks[5];
		for (int i = 0; i < 4; i++) {
			CurrentStep = "fixed allocate";
			cpp_blocks[i] = cpp.Allocate();
			rust_blocks[i] = cnc_heap_fixed_allocate(rust);
			Check("block id", cpp.ID(cpp_blocks[i]),
				cnc_heap_fixed_id(rust, rust_blocks[i]));
			// The block is `Size` bytes into the buffer (`HEAP.H:58-59`).
			Check("operator[] id", cpp.ID(cpp[i]),
				cnc_heap_fixed_id(rust, cnc_heap_fixed_block(rust, i)));
			CompareFixed(cpp, rust);
		}
		CurrentStep = "fixed exhaustion";
		cpp_blocks[4] = cpp.Allocate();
		rust_blocks[4] = cnc_heap_fixed_allocate(rust);
		Check("fifth block is null", cpp_blocks[4] == 0, rust_blocks[4] == 0);
		CompareFixed(cpp, rust);

		// Free: null, outside, a live block, and the double free (`:255-267`).
		CurrentStep = "fixed free null";
		Check("free(NULL)", cpp.Free(0), cnc_heap_fixed_free(rust, 0));
		CurrentStep = "fixed free outside";
		Check("free(outside)",
			cpp.Free((char *)cpp_blocks[0] + 1000),
			cnc_heap_fixed_free(rust, (char *)rust_blocks[0] + 1000));
		CurrentStep = "fixed free live";
		Check("free(block 1)",
			cpp.Free(cpp_blocks[1]), cnc_heap_fixed_free(rust, rust_blocks[1]));
		CompareFixed(cpp, rust);
		CurrentStep = "fixed free twice";
		Check("free(block 1) again",
			cpp.Free(cpp_blocks[1]), cnc_heap_fixed_free(rust, rust_blocks[1]));
		CompareFixed(cpp, rust);

		// First false flag reuse (`:224-232`).
		CurrentStep = "fixed reuse";
		cpp_blocks[1] = cpp.Allocate();
		rust_blocks[1] = cnc_heap_fixed_allocate(rust);
		Check("reused block id", cpp.ID(cpp_blocks[1]),
			cnc_heap_fixed_id(rust, rust_blocks[1]));
		CompareFixed(cpp, rust);

		// Free_All resets the count and the flags (`:343-348`).
		CurrentStep = "fixed free_all";
		Check("Free_All", cpp.Free_All(), cnc_heap_fixed_free_all(rust));
		CompareFixed(cpp, rust);
		cpp_blocks[0] = cpp.Allocate();
		rust_blocks[0] = cnc_heap_fixed_allocate(rust);
		Check("post Free_All allocate id", cpp.ID(cpp_blocks[0]),
			cnc_heap_fixed_id(rust, rust_blocks[0]));
		CompareFixed(cpp, rust);

		// Clear frees the internal buffer (`:314-325`) and resets.
		CurrentStep = "fixed clear";
		cpp.Clear();
		cnc_heap_fixed_clear(rust);
		CompareFixed(cpp, rust);

		cnc_heap_fixed_destroy(rust);
		cnc_heap_fixed_destroy(rust_zero);
	}

	// Caller-supplied buffers: used (`:195-197`), never freed (`:314-317`).
	{
		CurrentStep = "fixed external buffer";
		std::vector<unsigned char> cpp_buffer(4 * 8, 0x5a);
		std::vector<unsigned char> rust_buffer(4 * 8, 0x5a);
		FixedHeapClass cpp(8);
		void *rust = cnc_heap_fixed_new(8);
		Check("Set_Heap(external)",
			cpp.Set_Heap(4, cpp_buffer.data()),
			cnc_heap_fixed_set_heap(rust, 4, rust_buffer.data()));
		CompareFixed(cpp, rust);

		void *cpp_block = cpp.Allocate();
		void *rust_block = cnc_heap_fixed_allocate(rust);
		Check("external block id", cpp.ID(cpp_block),
			cnc_heap_fixed_id(rust, rust_block));
		std::memset(cpp_block, 0x11, 8);
		std::memset(rust_block, 0x11, 8);
		Check("block is the caller's memory", cpp.ID(cpp_block),
			cnc_heap_fixed_id(rust, rust_buffer.data()));

		CurrentStep = "fixed external clear";
		cpp.Clear();
		cnc_heap_fixed_clear(rust);
		CompareFixed(cpp, rust);
		// The caller's buffer was not freed and still holds the write.
		Check("caller buffer[0]", cpp_buffer[0], rust_buffer[0]);
		cnc_heap_fixed_destroy(rust);
	}

	// --- FixedIHeapClass --------------------------------------------------
	{
		CurrentStep = "indexed fresh";
		FixedIHeapClass cpp(8);
		void *rust = cnc_heap_indexed_new(8);
		CompareIndexed(cpp, rust);
		Check("id(NULL)", cpp.ID(0), cnc_heap_indexed_id(rust, 0));

		CurrentStep = "indexed zero count";
		Check("Set_Heap(0)",
			cpp.Set_Heap(0, 0), cnc_heap_indexed_set_heap(rust, 0, 0));
		CompareIndexed(cpp, rust);
		Check("allocate(null)", cpp.Allocate() == 0,
			cnc_heap_indexed_allocate(rust) == 0);

		CurrentStep = "indexed set_heap";
		Check("Set_Heap(4)",
			cpp.Set_Heap(4, 0), cnc_heap_indexed_set_heap(rust, 4, 0));
		CompareIndexed(cpp, rust);

		void *cpp_blocks[4];
		void *rust_blocks[4];
		for (int i = 0; i < 3; i++) {
			CurrentStep = "indexed allocate";
			cpp_blocks[i] = cpp.Allocate();
			rust_blocks[i] = cnc_heap_indexed_allocate(rust);
			Check("block id", cpp.ID(cpp_blocks[i]),
				cnc_heap_indexed_id(rust, rust_blocks[i]));
			// `:447-448` zeroes the block on allocation.
			CheckBytes("zeroed block", cpp_blocks[i], rust_blocks[i], 8);
			CompareIndexed(cpp, rust);
		}
		// The active vector is in allocation order (`:447`).
		for (int i = 0; i < 3; i++) {
			CurrentStep = "indexed active order";
			void *cpp_ptr = cpp.Active_Ptr(i);
			void *rust_ptr = cnc_heap_indexed_active_ptr(rust, i);
			Check("Active_Ptr id", cpp.ID(cpp_ptr),
				cnc_heap_indexed_id(rust, rust_ptr));
			Check("Active_Ptr == allocated block",
				cpp_ptr == cpp_blocks[i], rust_ptr == rust_blocks[i]);
			Check("Logical_ID", cpp.Logical_ID(cpp_ptr),
				cnc_heap_indexed_logical_id_ptr(rust, rust_ptr));
			Check("Logical_ID(index)", cpp.Logical_ID(i),
				cnc_heap_indexed_logical_id_index(rust, i));
		}
		CurrentStep = "indexed logical id miss";
		Check("Logical_ID(NULL)", cpp.Logical_ID((void const *)0),
			cnc_heap_indexed_logical_id_ptr(rust, 0));
		Check("Logical_ID(outside)",
			cpp.Logical_ID((void const *)0x1000),
			cnc_heap_indexed_logical_id_ptr(rust, (void const *)0x1000));

		// Dirty a block, free it, reallocate: the block is zeroed again.
		CurrentStep = "indexed reuse";
		std::memset(cpp_blocks[1], 0x77, 8);
		std::memset(rust_blocks[1], 0x77, 8);
		Check("free(block 1) returns false",
			cpp.Free(cpp_blocks[1]), cnc_heap_indexed_free(rust, rust_blocks[1]));
		CompareIndexed(cpp, rust);
		cpp_blocks[1] = cpp.Allocate();
		rust_blocks[1] = cnc_heap_indexed_allocate(rust);
		Check("reused block id", cpp.ID(cpp_blocks[1]),
			cnc_heap_indexed_id(rust, rust_blocks[1]));
		CheckBytes("re-zeroed block", cpp_blocks[1], rust_blocks[1], 8);

		// The active vector shifted the freed slot out and the new block in
		// (`VECTOR.H:663-684`, `HEAP.CPP:475`).
		for (int i = 0; i < 3; i++) {
			CurrentStep = "indexed active after free";
			Check("Active_Ptr id", cpp.ID(cpp.Active_Ptr(i)),
				cnc_heap_indexed_id(rust, cnc_heap_indexed_active_ptr(rust, i)));
		}

		CurrentStep = "indexed free_all";
		Check("Free_All", cpp.Free_All(), cnc_heap_indexed_free_all(rust));
		CompareIndexed(cpp, rust);

		CurrentStep = "indexed clear";
		cpp.Clear();
		cnc_heap_indexed_clear(rust);
		CompareIndexed(cpp, rust);
		Check("allocate after clear", cpp.Allocate() == 0,
			cnc_heap_indexed_allocate(rust) == 0);

		cnc_heap_indexed_destroy(rust);
	}

	// --- TFixedIHeapClass<AircraftClass> ----------------------------------
	{
		CurrentStep = "typed fresh";
		TFixedIHeapClass<AircraftClass> cpp;
		void *rust = cnc_heap_record_new();
		CompareRecord(cpp, rust);
		Check("block size", (long long)sizeof(AircraftClass),
			(long long)cnc_heap_record_size());

		CurrentStep = "typed zero count";
		Check("Set_Heap(0)",
			cpp.Set_Heap(0, 0), cnc_heap_record_set_heap(rust, 0, 0));
		CompareRecord(cpp, rust);

		CurrentStep = "typed set_heap";
		Check("Set_Heap(3)",
			cpp.Set_Heap(3, 0), cnc_heap_record_set_heap(rust, 3, 0));
		CompareRecord(cpp, rust);

		AircraftClass *cpp_blocks[3];
		void *rust_blocks[3];
		for (int i = 0; i < 3; i++) {
			CurrentStep = "typed allocate";
			cpp_blocks[i] = cpp.Alloc();
			rust_blocks[i] = cnc_heap_record_alloc(rust);
			Check("block id", cpp.ID(cpp_blocks[i]),
				cnc_heap_record_id(rust, rust_blocks[i]));
			Check("Ptr id", cpp.ID(cpp.Ptr(i)),
				cnc_heap_record_id(rust, cnc_heap_record_ptr(rust, i)));
			Check("Raw_Ptr id", cpp.ID(cpp.Raw_Ptr(i)),
				cnc_heap_record_id(rust, cnc_heap_record_raw_ptr(rust, i)));
			CompareRecord(cpp, rust);
		}
		CurrentStep = "typed raw_ptr bounds";
		Check("Raw_Ptr(-1)", cpp.Raw_Ptr(-1) == 0,
			cnc_heap_record_raw_ptr(rust, -1) == 0);
		Check("Raw_Ptr(3)", cpp.Raw_Ptr(3) == 0,
			cnc_heap_record_raw_ptr(rust, 3) == 0);

		// The typed Free calls the base free and still returns false
		// (`HEAP.CPP:470-476`).
		CurrentStep = "typed free";
		Check("Free(block 1)", cpp.Free(cpp_blocks[1]),
			cnc_heap_record_free(rust, rust_blocks[1]));
		CompareRecord(cpp, rust);

		// Save: count, then each live block's index and record bytes
		// (`:529,541,546`).
		CurrentStep = "typed save";
		for (int i = 0; i < 3; i++) {
			if (i == 1) continue;
			std::memset(cpp_blocks[i], 0x50 + i, sizeof(AircraftClass));
			cnc_heap_record_fill(rust_blocks[i], 0x50 + i,
				(int)sizeof(AircraftClass));
		}
		Pipe cpp_pipe;
		void *rust_pipe = cnc_heap_pipe_new();
		Check("Save", cpp.Save(cpp_pipe), cnc_heap_record_save(rust, rust_pipe));
		Check("stream length", cpp_pipe.Length, cnc_heap_pipe_length(rust_pipe));
		CheckBytes("stream", cpp_pipe.Buffer, cnc_heap_pipe_bytes(rust_pipe),
			cpp_pipe.Length);
		Check("record bytes", cnc_heap_record_byte(rust_blocks[0], 0),
			(int)(unsigned char)0x50);

		// Load into a fresh heap of the same size (`:576-610`).
		CurrentStep = "typed load";
		TFixedIHeapClass<AircraftClass> cpp_loaded;
		cpp_loaded.Set_Heap(3, 0);
		void *rust_loaded = cnc_heap_record_new();
		cnc_heap_record_set_heap(rust_loaded, 3, 0);
		Straw cpp_straw;
		cpp_straw.Fill(cpp_pipe.Buffer, cpp_pipe.Length);
		void *rust_straw = cnc_heap_straw_new();
		cnc_heap_straw_fill(rust_straw, cpp_pipe.Buffer, cpp_pipe.Length);
		Check("Load", cpp_loaded.Load(cpp_straw),
			cnc_heap_record_load(rust_loaded, rust_straw));
		CompareRecord(cpp_loaded, rust_loaded);
		Check("straw offset", cpp_straw.Offset, cnc_heap_straw_offset(rust_straw));
		for (int i = 0; i < 2; i++) {
			CurrentStep = "typed loaded block";
			Check("Ptr id", cpp_loaded.ID(cpp_loaded.Ptr(i)),
				cnc_heap_record_id(rust_loaded, cnc_heap_record_ptr(rust_loaded, i)));
			CheckBytes("loaded bytes", cpp_loaded.Ptr(i),
				cnc_heap_record_ptr(rust_loaded, i), (int)sizeof(AircraftClass));
		}
		// The flags were set (`:602`): the heap is full.
		CurrentStep = "typed loaded full";
		Check("allocate is null", cpp_loaded.Alloc() == 0,
			cnc_heap_record_alloc(rust_loaded) == 0);

		// `Code_Pointers`/`Decode_Pointers` walk the live blocks (`:633-...`)
		// and, over the opaque records, change nothing.
		CurrentStep = "typed pointer walk";
		cpp_loaded.Code_Pointers();
		cnc_heap_record_code_pointers(rust_loaded);
		cpp_loaded.Decode_Pointers();
		cnc_heap_record_decode_pointers(rust_loaded);
		for (int i = 0; i < 2; i++) {
			CheckBytes("walked bytes", cpp_loaded.Ptr(i),
				cnc_heap_record_ptr(rust_loaded, i), (int)sizeof(AircraftClass));
		}

		// Refusal: more objects than the heap can hold (`:583-585`).
		CurrentStep = "typed load too many";
		{
			TFixedIHeapClass<AircraftClass> cpp_over;
			cpp_over.Set_Heap(2, 0);
			void *rust_over = cnc_heap_record_new();
			cnc_heap_record_set_heap(rust_over, 2, 0);
			Straw cpp_over_straw;
			int over = 3;
			cpp_over_straw.Fill((unsigned char const *)&over, sizeof(over));
			void *rust_over_straw = cnc_heap_straw_new();
			cnc_heap_straw_fill(rust_over_straw, (unsigned char const *)&over,
				sizeof(over));
			Check("Load(3) refused", cpp_over.Load(cpp_over_straw),
				cnc_heap_record_load(rust_over, rust_over_straw));
			CompareRecord(cpp_over, rust_over);
			cnc_heap_straw_destroy(rust_over_straw);
			cnc_heap_record_destroy(rust_over);
		}

		// Refusal: a truncated count (`:576-577`).
		CurrentStep = "typed load truncated";
		{
			TFixedIHeapClass<AircraftClass> cpp_short;
			cpp_short.Set_Heap(2, 0);
			void *rust_short = cnc_heap_record_new();
			cnc_heap_record_set_heap(rust_short, 2, 0);
			unsigned char three[3] = {1, 0, 0};
			Straw cpp_short_straw;
			cpp_short_straw.Fill(three, 3);
			void *rust_short_straw = cnc_heap_straw_new();
			cnc_heap_straw_fill(rust_short_straw, three, 3);
			Check("Load(short) refused", cpp_short.Load(cpp_short_straw),
				cnc_heap_record_load(rust_short, rust_short_straw));
			CompareRecord(cpp_short, rust_short);
			cnc_heap_straw_destroy(rust_short_straw);
			cnc_heap_record_destroy(rust_short);
		}

		cnc_heap_straw_destroy(rust_straw);
		cnc_heap_pipe_destroy(rust_pipe);
		cnc_heap_record_destroy(rust_loaded);
		cnc_heap_record_destroy(rust);
	}

	std::printf("%s: %d checks, %d failures\n",
		Failures == 0 ? "all ok" : "FAILED", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
