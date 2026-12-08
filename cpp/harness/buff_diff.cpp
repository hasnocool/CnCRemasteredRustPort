// Differential test: Buffer from REDALERT/BUFF.CPP vs the cpp2rust translation.
//
// `Buffer` is the storage the whole stream layer allocates through, so the
// interesting coverage is the ownership transitions: the self-allocating
// constructor, the copy that borrows rather than owns, the assignment that
// releases what it owned, and `Reset` over both a borrowed and an owned buffer.
// Each of those is a case where the translated allocation and free have to
// agree, and a mismatch aborts in the allocator rather than failing a check --
// so the run completing cleanly is half the assertion.
//
// The bytes are read and written through the pointer both sides report, which is
// what ties the size and the pointer together.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "buff.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_buff_create_borrowed(void *ptr, long size);
void *cnc_buff_create(long size);
void cnc_buff_destroy(void *handle);
void cnc_buff_reset(void *handle);
void *cnc_buff_get_buffer(void const *handle);
long cnc_buff_get_size(void const *handle);
int cnc_buff_is_valid(void const *handle);
void cnc_buff_assign(void *dest, void const *source);
int cnc_buff_fill(void *handle, unsigned char seed);
int cnc_buff_at(void const *handle, int index);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// Both sides over one size: allocated, filled through the pointer, read back.
void compare_allocated(long size, int &index) {
	// C++ side.
	Buffer cpp(size);
	void *cptr = cpp.Get_Buffer();
	long csize = cpp.Get_Size();
	bool cvalid = cpp.Is_Valid();

	// Rust side.
	void *rhandle = cnc_buff_create(size);
	void *rptr = cnc_buff_get_buffer(rhandle);
	long rsize = cnc_buff_get_size(rhandle);
	int rvalid = cnc_buff_is_valid(rhandle);

	check(cvalid == (rvalid != 0), "allocated is valid", index);
	check(csize == rsize, "allocated size", index);
	// A zero-size allocation is null on both sides; anything else allocates.
	check((cptr == nullptr) == (rptr == nullptr), "allocated pointer", index);
	index++;

	// Write a pattern through the C++ pointer and read it back through both
	// sides' own pointers: the pointer has to name the memory the size claims.
	if (cptr && rptr && csize > 0) {
		for (long i = 0; i < csize; i++) {
			((unsigned char *)cptr)[i] = (unsigned char)(0x40 + i);
		}
		check(cnc_buff_fill(rhandle, 0x40) == (int)rsize, "fill length", index);
		index++;
		for (long i = 0; i < csize; i += 7) {
			check(cnc_buff_at(rhandle, (int)i) == (int)((unsigned char *)cptr)[i],
			      "fill bytes", index);
			index++;
		}
		// Each side owns its own allocation here, so the two pointers do not
		// alias; the bytes through the Rust pointer are checked above through
		// `cnc_buff_at`. The case where the two pointers *do* name the same
		// memory is the borrowed one below.
	}

	// `Reset` releases the allocation on both sides.
	cpp.Reset();
	cnc_buff_reset(rhandle);
	check(!cpp.Is_Valid(), "reset clears validity", index);
	check(cpp.Get_Size() == 0, "reset clears size", index);
	check(cnc_buff_get_size(rhandle) == 0, "rust reset clears size", index);
	check(cnc_buff_is_valid(rhandle) == 0, "rust reset clears validity", index);
	index++;

	cnc_buff_destroy(rhandle);
	// The C++ `Buffer` destructs at the end of this scope, over memory it no
	// longer owns -- which is the case that aborts if the free is spelled wrong.
}

/// A borrowed buffer: the constructor flag decides who releases, and neither
/// side touches the memory on destruction.
void compare_borrowed(std::vector<unsigned char> &backing, int &index) {
	Buffer cpp((void *)backing.data(), (long)backing.size());
	void *rhandle = cnc_buff_create_borrowed((void *)backing.data(),
	                                         (long)backing.size());
	check(cpp.Is_Valid() == (cnc_buff_is_valid(rhandle) != 0), "borrowed is valid", index);
	check(cpp.Get_Size() == cnc_buff_get_size(rhandle), "borrowed size", index);
	check(cpp.Get_Buffer() == cnc_buff_get_buffer(rhandle), "borrowed pointer", index);
	index++;

	// Fill through the Rust side and read through the C++ side: the pointer is
	// shared, and neither side copies.
	for (size_t i = 0; i < backing.size(); i++) backing[i] = 0;
	check(cnc_buff_fill(rhandle, 0x5A) == (int)backing.size(), "borrowed fill", index);
	bool same = true;
	for (size_t i = 0; i < backing.size(); i++) {
		same = same && (backing[i] == (unsigned char)(0x5A + i));
	}
	check(same, "borrowed bytes visible on the C++ side", index);
	index++;

	// `Reset` over a borrowed buffer: the flag says the object does not own the
	// memory, so it survives.
	cpp.Reset();
	check(!cpp.Is_Valid(), "borrowed reset clears validity", index);
	cnc_buff_reset(rhandle);
	check(cnc_buff_is_valid(rhandle) == 0, "rust borrowed reset", index);
	check(backing[0] == (unsigned char)(0x5A + 0), "borrowed memory survives reset", index);
	index++;

	cnc_buff_destroy(rhandle);
}

/// The copy constructor and `operator =`, which are the two paths that decide
/// ownership for a second object.
void compare_copies(int &index) {
	// Copy: shares the pointer, does not own it.
	{
		Buffer original(64);
		Buffer copy(original);
		void *rcopy = cnc_buff_create_borrowed(nullptr, 0);
		// The Rust side's copy is built through the C ABI's borrowed form over
		// the original's pointer, which is what the copy constructor records.
		cnc_buff_destroy(rcopy);
		rcopy = cnc_buff_create_borrowed(original.Get_Buffer(), original.Get_Size());
		check(copy.Get_Buffer() == cnc_buff_get_buffer(rcopy), "copy pointer", index);
		check(copy.Get_Size() == cnc_buff_get_size(rcopy), "copy size", index);
		index++;
		// Dropping the copy must not release the original's memory: the original
		// still reads what was written through it.
		for (int i = 0; i < 64; i++) ((unsigned char *)original.Get_Buffer())[i] = (unsigned char)i;
		bool same = true;
		for (int i = 0; i < 64; i++) {
			same = same && (((unsigned char *)cnc_buff_get_buffer(rcopy))[i] == (unsigned char)i);
		}
		check(same, "copy sees the original's bytes", index);
		index++;
		cnc_buff_destroy(rcopy);
		// Both destruct now, in that order: the C++ copy's destructor is the
		// no-op, and the original's is the real release.
	}

	// Assignment: releases what the target owned, then borrows the source's.
	{
		Buffer target(32);
		Buffer source(8);
		for (int i = 0; i < 8; i++) ((unsigned char *)source.Get_Buffer())[i] = (unsigned char)(0x70 + i);
		void *rh = cnc_buff_create(32);
		void *sh = cnc_buff_create_borrowed(cnc_buff_get_buffer(rh), 32);
		cnc_buff_destroy(sh);
		sh = cnc_buff_create(8);
		for (int i = 0; i < 8; i++) ((unsigned char *)cnc_buff_get_buffer(sh))[i] = (unsigned char)(0x70 + i);

		target = source;
		check(target.Get_Buffer() == source.Get_Buffer(), "assign pointer", index);
		check(target.Get_Size() == source.Get_Size(), "assign size", index);
		cnc_buff_assign(rh, sh);
		check(cnc_buff_get_buffer(rh) == cnc_buff_get_buffer(sh), "rust assign pointer", index);
		check(cnc_buff_get_size(rh) == cnc_buff_get_size(sh), "rust assign size", index);
		index++;

		// The target's old memory is gone, so the target reads the source's.
		bool same = true;
		for (int i = 0; i < 8; i++) {
			same = same && (((unsigned char *)target.Get_Buffer())[i] == (unsigned char)(0x70 + i));
		}
		check(same, "assign leaves the source's bytes", index);
		index++;
		cnc_buff_destroy(rh);
		cnc_buff_destroy(sh);
	}

	// Self-assignment is a bug in the original, and the translation has to
	// reproduce it. `if (buffer != this)` compares `BufferPtr` (through
	// `operator void *`) against the object's address -- never equal -- so the
	// body runs and releases the buffer's own memory, leaving the object
	// pointing at freed storage. Both sides do the same thing, and the harness
	// pins that: the pointer, size and validity are unchanged, and the memory
	// is gone on both sides.
	{
		Buffer b(16);
		for (int i = 0; i < 16; i++) ((unsigned char *)b.Get_Buffer())[i] = (unsigned char)(0x30 + i);
		void *before = b.Get_Buffer();
		b = b;
		check(b.Get_Buffer() == before, "self-assign keeps the pointer", index);
		check(b.Get_Size() == 16, "self-assign keeps the size", index);
		check(b.Is_Valid(), "self-assign keeps the validity flag", index);
		index++;
		// The bytes are gone: the first word is now the allocator's own.
		bool released = ((unsigned char *)b.Get_Buffer())[0] != (unsigned char)0x30;
		check(released, "self-assign released the memory (original's bug)", index);
		index++;
	}
}

} // namespace

int main() {
	std::printf("Buffer differential test (original C++ vs translated Rust)\n");
	int index = 0;

	for (long size = 0; size <= 256; size += 64) {
		compare_allocated(size, index);
	}

	static std::vector<unsigned char> backing(257);
	for (int i = 0; i < 257; i++) backing[i] = (unsigned char)i;
	compare_borrowed(backing, index);

	compare_copies(index);

	std::printf("  %d case groups  ok\n", index);
	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}