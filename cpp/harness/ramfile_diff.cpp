// Differential test: RAMFileClass from REDALERT/RAMFILE.CPP vs the cpp2rust
// translation.
//
// A file object whose storage is a caller-owned buffer instead of a disk: the
// same twelve members `RawFileClass` has, over memory the caller supplies. The
// interesting coverage is the places where the file interface and the buffer
// disagree, because those are where a translation of one and not the other
// shows up:
//
//   * a read that stops at the *file's* length rather than the buffer's size;
//   * a write that grows the file but not the buffer, and is truncated by the
//     room left;
//   * `Seek` in all three directions, with the clamping the original applies --
//     and the early return that makes a seek on a closed file a no-op;
//   * the constructor's two halves (caller-supplied buffer vs self-allocated),
//     where the allocation and the free must agree or the process dies in the
//     allocator rather than failing a check;
//   * the shipped surprise: a read on a closed file opens it *and closes it
//     again*, and `Open` resets the position to zero, so every transient read
//     starts from the beginning.
//
// Both sides drive the same sequence over the same buffer, and the bytes each
// one returns are compared byte for byte.
//
// The class is de-virtualised in the extraction (`tools/prepare_ramfile.py`):
// `wwfile.h`'s `FileClass` is a pure abstract base, and with it in place cpp2rust
// drops all twelve method bodies while keeping the constructor. Both halves
// compile the same de-virtualised header, so the ABC's dispatch is what is
// removed -- not the module's behaviour.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "ramfile.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_ramfile_create(void *buffer, int len);
void cnc_ramfile_destroy(void *handle);
int cnc_ramfile_is_available(void const *handle);
int cnc_ramfile_is_open(void const *handle);
int cnc_ramfile_open(void *handle, int access);
int cnc_ramfile_create_file(void *handle);
int cnc_ramfile_delete(void *handle);
int cnc_ramfile_read(void *handle, void *out, int len);
void *cnc_ramfile_create_allocating(int len);
int cnc_ramfile_write(void *handle, void const *src, int len);
int cnc_ramfile_seek(void *handle, int pos, int dir);
int cnc_ramfile_size(void const *handle);
void cnc_ramfile_close(void *handle);
int cnc_ramfile_byte_at(void const *handle, int index);
int cnc_ramfile_dump(void const *handle, unsigned char *out, int capacity);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// One step both sides are driven through, in the same order.
struct Step {
	char const *what;		///< What the step does, for the failure message.
	int kind;				///< 0=open, 1=read, 2=write, 3=seek, 4=close, 5=size,
								///< 6=create, 7=delete, 8=is_open, 9=is_available.
	int a, b;				///< The step's two integer arguments.
	std::vector<uint8_t> data;	///< The bytes a write sends.
};

/// Drive one step on the C++ side, returning what it reported.
int cpp_step(RAMFileClass &f, Step const &s, std::vector<uint8_t> &out) {
	switch (s.kind) {
		case 0: return f.Open(s.a);
		case 1: {
			out.assign(s.a, 0);
			int n = f.Read(out.data(), s.a);
			out.resize(n < 0 ? 0 : n);
			return n;
		}
		case 2: return f.Write(s.data.data(), (int)s.data.size());
		case 3: return f.Seek(s.a, s.b);
		case 4: f.Close(); return 0;
		case 5: return f.Size();
		case 6: return f.Create();
		case 7: return f.Delete();
		case 8: return f.Is_Open();
		case 9: return f.Is_Available(0);
		default: return -1;
	}
}

/// Drive the same step on the Rust side.
int rust_step(void *h, Step const &s, std::vector<uint8_t> &out) {
	switch (s.kind) {
		case 0: return cnc_ramfile_open(h, s.a);
		case 1: {
			out.assign(s.a, 0);
			int n = cnc_ramfile_read(h, out.data(), s.a);
			out.resize(n < 0 ? 0 : n);
			return n;
		}
		case 2: return cnc_ramfile_write(h, s.data.data(), (int)s.data.size());
		case 3: return cnc_ramfile_seek(h, s.a, s.b);
		case 4: cnc_ramfile_close(h); return 0;
		case 5: return cnc_ramfile_size(h);
		case 6: return cnc_ramfile_create_file(h);
		case 7: return cnc_ramfile_delete(h);
		case 8: return cnc_ramfile_is_open(h);
		case 9: return cnc_ramfile_is_available(h);
		default: return -1;
	}
}

/// Both sides over one sequence of steps, comparing every return value and
/// every byte read.
void compare_sequence(std::vector<Step> const &steps, int &index) {
	// Each side gets its own buffer with the same contents, so neither can
	// observe the other's writes.
	std::vector<uint8_t> buffer(96);
	for (size_t i = 0; i < buffer.size(); i++) {
		buffer[i] = (uint8_t)(i * 7 + 3);
	}
	std::vector<uint8_t> buffer2 = buffer;

	int file_len = (int)buffer.size();
	RAMFileClass cpp(buffer.data(), file_len);
	void *rust = cnc_ramfile_create(buffer2.data(), file_len);

	for (Step const & s : steps) {
		std::vector<uint8_t> cout, rout;
		int c = cpp_step(cpp, s, cout);
		int r = rust_step(rust, s, rout);
		check(c == r, s.what, index);
		check(cout == rout, "and the bytes agree", index);
		index++;
	}

	// The whole buffer at the end, through each side's own accessor.
	std::vector<uint8_t> cdump(buffer.size(), 0);
	std::vector<uint8_t> rdump(buffer.size(), 0);
	int cn = cnc_ramfile_dump(rust, rdump.data(), (int)rdump.size());
	// The C++ side has no public accessor, so its bytes are read back through
	// the file interface itself: open for read and pull the whole file.
	RAMFileClass probe(buffer.data(), file_len);
	probe.Open(1 /* READ */);
	int pn = probe.Read(cdump.data(), (int)cdump.size());
	check(pn == cn, "the two buffers are the same length", index);
	check(cdump == rdump, "and hold the same bytes", index);
	index++;

	// One byte at a time, through the Rust side's byte accessor.
	bool bytes_ok = true;
	for (size_t i = 0; i < buffer.size(); i++) {
		if (cnc_ramfile_byte_at(rust, (int)i) != (int)buffer[i]) {
			bytes_ok = false;
			break;
		}
	}
	check(bytes_ok, "every byte of the buffer reads back", index);
	index++;

	cnc_ramfile_destroy(rust);
}

/// A read/write/seek sequence over a file held open.
void open_sequence(int &index) {
	std::vector<Step> steps;
	steps.push_back({"open for read", 0, 1, 0, {}});
	steps.push_back({"read 20", 1, 20, 0, {}});
	steps.push_back({"read 20 again", 1, 20, 0, {}});
	steps.push_back({"seek absolute 40", 3, 40, 0, {}});
	steps.push_back({"read 80", 1, 80, 0, {}});
	steps.push_back({"seek relative 10", 3, 10, 1, {}});
	steps.push_back({"read 5", 1, 5, 0, {}});
	steps.push_back({"seek from end -4", 3, -4, 2, {}});
	steps.push_back({"read 4", 1, 4, 0, {}});
	steps.push_back({"seek past the end", 3, 1000, 2, {}});
	steps.push_back({"read 8", 1, 8, 0, {}});
	steps.push_back({"seek before zero", 3, -5000, 1, {}});
	steps.push_back({"read 8", 1, 8, 0, {}});
	steps.push_back({"is open", 8, 0, 0, {}});
	steps.push_back({"is available", 9, 0, 0, {}});
	steps.push_back({"close", 4, 0, 0, {}});
	steps.push_back({"is open after close", 8, 0, 0, {}});
	compare_sequence(steps, index);
}

/// A write sequence: writes grow the file, writes past the buffer are
/// truncated, and seeking past the length with write access grows it.
void write_sequence(int &index) {
	std::vector<Step> steps;
	steps.push_back({"open for write", 0, 2, 0, {}});
	steps.push_back({"size after write-open", 5, 0, 0, {}});
	steps.push_back({"write 5", 2, 0, 0, {'h', 'e', 'l', 'l', 'o'}});
	steps.push_back({"size after 5", 5, 0, 0, {}});
	steps.push_back({"write 40", 2, 0, 0,
	                 std::vector<uint8_t>(40, 0x5A)});
	steps.push_back({"size after 40", 5, 0, 0, {}});
	steps.push_back({"write 100 more", 2, 0, 0,
	                 std::vector<uint8_t>(100, 0x33)});
	steps.push_back({"size after the overrun", 5, 0, 0, {}});
	steps.push_back({"seek 0", 3, 0, 0, {}});
	steps.push_back({"read 96", 1, 96, 0, {}});
	compare_sequence(steps, index);
}

/// The shipped surprise: a read on a closed file opens it, reads from zero, and
/// closes it again -- so two transient reads return the same bytes, not
/// successive ones.
void transient_sequence(int &index) {
	std::vector<Step> steps;
	steps.push_back({"transient read 16", 1, 16, 0, {}});
	steps.push_back({"transient read 16 again", 1, 16, 0, {}});
	steps.push_back({"size", 5, 0, 0, {}});
	steps.push_back({"is open", 8, 0, 0, {}});
	steps.push_back({"transient read 96", 1, 96, 0, {}});
	compare_sequence(steps, index);
}

/// Create/Delete on an open file and a closed one.
void create_delete_sequence(int &index) {
	std::vector<Step> steps;
	steps.push_back({"create while open", 6, 0, 0, {}});
	steps.push_back({"size", 5, 0, 0, {}});
	steps.push_back({"open", 0, 1, 0, {}});
	steps.push_back({"create while open now", 6, 0, 0, {}});
	steps.push_back({"delete while open now", 7, 0, 0, {}});
	steps.push_back({"close", 4, 0, 0, {}});
	steps.push_back({"create while closed", 6, 0, 0, {}});
	steps.push_back({"size", 5, 0, 0, {}});
	steps.push_back({"delete while closed", 7, 0, 0, {}});
	compare_sequence(steps, index);
}

/// The constructor's second half: a null buffer with a non-zero length means
/// the object allocates its own, and it must free it with the same length or
/// the process dies in the allocator.
void self_allocated(int &index) {
	const int len = 48;
	RAMFileClass cpp(NULL, len);
	void *rust = cnc_ramfile_create_allocating(len);
	check(cpp.Is_Available(0) == (cnc_ramfile_is_available(rust) != 0),
	      "self-allocated: available", index);
	check(cpp.Size() == cnc_ramfile_size(rust), "self-allocated: size", index);
	// Write into one, read it back on the other -- the two objects share
	// nothing, so this is the wrapper's own round trip.
	cpp.Open(2 /* WRITE */);
	cpp.Write("twelve byt", 10);
	std::vector<uint8_t> out(len, 0);
	cnc_ramfile_open(rust, 2 /* WRITE */);
	cnc_ramfile_write(rust, "twelve byt", 10);
	cnc_ramfile_close(rust);
	int n = cnc_ramfile_read(rust, out.data(), len);
	check(n == 10, "self-allocated: the write landed", index);
	check(std::memcmp(out.data(), "twelve byt", 10) == 0,
	      "self-allocated: and read back", index);
	(void)cpp;
	cnc_ramfile_destroy(rust);
	index++;
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> a read/write/seek sequence over an open file\n");
	open_sequence(index);

	std::printf("==> a write sequence, with growth and overrun\n");
	write_sequence(index);

	std::printf("==> transient reads (the shipped open/close reset)\n");
	transient_sequence(index);

	std::printf("==> create and delete\n");
	create_delete_sequence(index);

	std::printf("==> a self-allocated buffer\n");
	self_allocated(index);

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}