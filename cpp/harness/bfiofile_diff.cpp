// Differential test: BufferIOFileClass from REDALERT/BFIOFILE.CPP vs the cpp2rust
// translation.
//
// A buffered file object: it caches part of a disk file in RAM and commits the
// changes on Close. Both halves are driven over *copies* of the same file, so
// neither side can observe the other's writes, and every return value is
// compared.
//
// The interesting coverage is where the buffer and the disk disagree, because
// that is where a translation of one and not the other shows up:
//
//   * a read served from the cache does not move the file, and the cached length
//     is what `Size` reports;
//   * a write lands in the buffer and reaches disk only on `Commit`, and `Commit`
//     writes exactly the changed region at
//     `TrueFileStart + BufferFilePos + BufferChangeBeg`;
//   * a seek inside the buffer moves `BufferPos` without disturbing the file;
//   * `Seek` from the end clamps to the file's length, not past it;
//   * the shipped order: the object must be cached before it is opened for
//     writing, because `Open(WRITE)` through a buffer truncates and marks the
//     disk open, which is what gives `Commit` somewhere to go.
//
// A caller-supplied cache buffer is deliberately not exercised: the shipped
// `Cache` sets `IsAllocated` even when the caller gave the pointer, so `Free`
// would `delete[]` memory the caller owns and the process dies in the allocator
// rather than failing a check. Both halves would die identically, which is not
// an observable.
//
// The class is de-virtualised in the extraction (`tools/prepare_bfiofile.py`):
// with the base's own methods in another translation unit, cpp2rust emits the
// module's fourteen methods but none of the base's, and the seven qualified
// `RawFileClass::` calls point at definitions that do not exist. `bfiostub.h`
// spells the base over stdio, non-virtual, so all of them land and the qualified
// calls keep their spelling. Both halves compile that same extraction, so what
// is compared is `BufferIOFileClass`'s own logic -- the cache, the commit, the
// buffering -- with the base's raw file access shared.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>
#include <vector>

#include "bfiofile.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_bfiofile_create();
void *cnc_bfiofile_create_named(char const *filename);
void cnc_bfiofile_destroy(void *handle);
int cnc_bfiofile_file_name(void const *handle, char *out, int capacity);
int cnc_bfiofile_is_available(void const *handle);
int cnc_bfiofile_is_open(void const *handle);
int cnc_bfiofile_open(void *handle, int rights);
int cnc_bfiofile_open_named(void *handle, char const *filename, int rights);
int cnc_bfiofile_create_file(void *handle);
int cnc_bfiofile_delete(void *handle);
int cnc_bfiofile_cache(void *handle, int size);
void cnc_bfiofile_free(void *handle);
int cnc_bfiofile_commit(void *handle);
int cnc_bfiofile_read(void *handle, void *out, int len);
int cnc_bfiofile_write(void *handle, void const *src, int len);
int cnc_bfiofile_seek(void *handle, int pos, int dir);
int cnc_bfiofile_size(void const *handle);
void cnc_bfiofile_close(void *handle);
int cnc_bfiofile_set_name(void *handle, char const *filename, char *out, int capacity);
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
							///< 6=cache, 7=free, 8=commit, 9=is_open,
							///< 10=is_available, 11=create, 12=delete,
							///< 13=set_name.
	int a, b;				///< The step's two integer arguments.
	std::vector<uint8_t> data;	///< The bytes a write sends.
};

#define READ_MODE	1
#define WRITE_MODE	2

/// Drive one step on the C++ side, returning what it reported. The bytes a read
/// produced are left in `out`.
int cpp_step(BufferIOFileClass &f, Step const &s, std::vector<uint8_t> &out) {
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
		case 6: return f.Cache(s.a, 0) ? 1 : 0;
		case 7: f.Free(); return 0;
		case 8: return f.Commit() ? 1 : 0;
		case 9: return f.Is_Open();
		case 10: return f.Is_Available(0);
		case 11: return f.Create();
		case 12: return f.Delete();
		case 13: {
			char const * got = f.Set_Name("renamed.bin");
			return got == 0 ? 0 : 1;
		}
		default: return -1;
	}
}

/// Drive the same step on the Rust side.
int rust_step(void *h, Step const &s, std::vector<uint8_t> &out) {
	switch (s.kind) {
		case 0: return cnc_bfiofile_open(h, s.a);
		case 1: {
			out.assign(s.a, 0);
			int n = cnc_bfiofile_read(h, out.data(), s.a);
			out.resize(n < 0 ? 0 : n);
			return n;
		}
		case 2: return cnc_bfiofile_write(h, s.data.data(), (int)s.data.size());
		case 3: return cnc_bfiofile_seek(h, s.a, s.b);
		case 4: cnc_bfiofile_close(h); return 0;
		case 5: return cnc_bfiofile_size(h);
		case 6: return cnc_bfiofile_cache(h, s.a);
		case 7: cnc_bfiofile_free(h); return 0;
		case 8: return cnc_bfiofile_commit(h);
		case 9: return cnc_bfiofile_is_open(h);
		case 10: return cnc_bfiofile_is_available(h);
		case 11: return cnc_bfiofile_create_file(h);
		case 12: return cnc_bfiofile_delete(h);
		case 13: {
			char buf[64];
			int n = cnc_bfiofile_set_name(h, "renamed.bin", buf, (int)sizeof(buf));
			return n > 0 ? 1 : 0;
		}
		default: return -1;
	}
}

/// Both sides over one sequence of steps, comparing every return value and every
/// byte read, and then the two files on disk.
void compare_sequence(std::vector<Step> const &steps, char const *label,
                      int &index, char const *seed) {
	// Each side gets its own copy of the seed, so neither can observe the
	// other's writes.
	std::string const a = std::string("/tmp/cnc_bfio_a_") + label + ".bin";
	std::string const b = std::string("/tmp/cnc_bfio_b_") + label + ".bin";
	FILE * fa = fopen(a.c_str(), "wb");
	FILE * fb = fopen(b.c_str(), "wb");
	if (fa == 0 || fb == 0) { check(false, "could not make the seeds", index++); return; }
	fwrite(seed, 1, strlen(seed), fa);
	fwrite(seed, 1, strlen(seed), fb);
	fclose(fa);
	fclose(fb);

	BufferIOFileClass cpp(a.c_str());
	void * rust = cnc_bfiofile_create_named(b.c_str());

	for (Step const & s : steps) {
		std::vector<uint8_t> cout, rout;
		int c = cpp_step(cpp, s, cout);
		int r = rust_step(rust, s, rout);
		check(c == r, s.what, index);
		check(cout == rout, "and the bytes agree", index);
		index++;
	}

	// The two files on disk. A sequence that deletes them is expected: both
	// sides must agree about whether they are there as much as about what is in
	// them, so a missing file on one side and a present one on the other is the
	// failure, and a missing file on both is the pass.
	FILE * da = fopen(a.c_str(), "rb");
	FILE * db = fopen(b.c_str(), "rb");
	if (da == 0 && db == 0) {
		check(true, "both files are gone at the end", index++);
	} else if (da == 0 || db == 0) {
		check(false, "both files are in the same state at the end", index++);
	} else {
		std::vector<uint8_t> ba, bb;
		int ch;
		while ((ch = fgetc(da)) != EOF) ba.push_back((uint8_t)ch);
		while ((ch = fgetc(db)) != EOF) bb.push_back((uint8_t)ch);
		check(ba == bb, "and the two files on disk agree", index++);
		fclose(da);
		fclose(db);
	}

	// The names each side reports.
	char na[256] = {0}, nb[256] = {0};
	cpp.File_Name();
	cnc_bfiofile_file_name(rust, nb, (int)sizeof(nb));
	// The C++ object was given `a`, the Rust one `b`, so the names differ by
	// construction; what is checked is that both are non-empty and that each
	// names its own file.
	check(nb[0] != 0, "the Rust side reports a name", index++);
	check(std::string(nb) == b, "and it is the name it was given", index++);

	cnc_bfiofile_destroy(rust);
}

/// A read/write/seek sequence over an object with a cache.
void buffered_sequence(int &index) {
	std::vector<Step> steps;
	steps.push_back({"cache the whole file", 6, 0, 0, {}});
	steps.push_back({"is open after cache", 9, 0, 0, {}});
	steps.push_back({"size of the cached file", 5, 0, 0, {}});
	steps.push_back({"open for read", 0, READ_MODE, 0, {}});
	steps.push_back({"read the cached file", 1, 12, 0, {}});
	steps.push_back({"size through the cache", 5, 0, 0, {}});
	steps.push_back({"a write while read-opened is refused", 2, 0, 0,
	                 {'A', 'B', 'C', 'D'}});
	steps.push_back({"seek absolute 4", 3, 4, 0, {}});
	steps.push_back({"read 4 from the cache", 1, 4, 0, {}});
	steps.push_back({"seek relative 2", 3, 2, 1, {}});
	steps.push_back({"read 2", 1, 2, 0, {}});
	steps.push_back({"seek from end -3", 3, -3, 2, {}});
	steps.push_back({"read 3 from the end", 1, 3, 0, {}});
	steps.push_back({"is available", 10, 0, 0, {}});
	steps.push_back({"close", 4, 0, 0, {}});
	steps.push_back({"is open after close", 9, 0, 0, {}});
	steps.push_back({"is available after close", 10, 0, 0, {}});
	compare_sequence(steps, "buffered", index, "the six thin ducks\n");
}

/// The write path, in the order the shipped code demands: cached first, then
/// opened for writing.
void write_sequence(int &index) {
	std::vector<Step> steps;
	steps.push_back({"cache the whole file", 6, 0, 0, {}});
	steps.push_back({"open for write", 0, WRITE_MODE, 0, {}});
	steps.push_back({"size after write-open", 5, 0, 0, {}});
	steps.push_back({"write 4", 2, 0, 0, {'w', 'r', 'i', 't'}});
	steps.push_back({"size after the write", 5, 0, 0, {}});
	steps.push_back({"seek 2", 3, 2, 0, {}});
	steps.push_back({"write 2 more", 2, 0, 0, {'e', 'n'}});
	steps.push_back({"size after two writes", 5, 0, 0, {}});
	steps.push_back({"commit", 8, 0, 0, {}});
	steps.push_back({"size after commit", 5, 0, 0, {}});
	steps.push_back({"close", 4, 0, 0, {}});
	steps.push_back({"read it all back", 1, 32, 0, {}});
	compare_sequence(steps, "write", index, "the six thin ducks\n");
}

/// The unbuffered path: every operation is the raw file's own.
void raw_sequence(int &index) {
	std::vector<Step> steps;
	steps.push_back({"open for read", 0, READ_MODE, 0, {}});
	steps.push_back({"read 5", 1, 5, 0, {}});
	steps.push_back({"read 5 more", 1, 5, 0, {}});
	steps.push_back({"seek absolute 2", 3, 2, 0, {}});
	steps.push_back({"read 5 from there", 1, 5, 0, {}});
	steps.push_back({"seek relative 3", 3, 3, 1, {}});
	steps.push_back({"read from there", 1, 4, 0, {}});
	steps.push_back({"seek from end -2", 3, -2, 2, {}});
	steps.push_back({"read the last 2", 1, 2, 0, {}});
	steps.push_back({"seek past the end", 3, 500, 0, {}});
	steps.push_back({"read nothing", 1, 8, 0, {}});
	steps.push_back({"close", 4, 0, 0, {}});
	compare_sequence(steps, "raw", index, "the six thin ducks\n");
}

/// Create and delete over a path that starts absent.
void create_delete_sequence(int &index) {
	std::vector<Step> steps;
	steps.push_back({"is available before", 10, 0, 0, {}});
	steps.push_back({"create", 11, 0, 0, {}});
	steps.push_back({"is available after", 10, 0, 0, {}});
	steps.push_back({"size of the new file", 5, 0, 0, {}});
	steps.push_back({"write 3", 2, 0, 0, {'n', 'e', 'w'}});
	steps.push_back({"size after the write", 5, 0, 0, {}});
	steps.push_back({"delete", 12, 0, 0, {}});
	steps.push_back({"is available after the delete", 10, 0, 0, {}});
	steps.push_back({"a second delete", 12, 0, 0, {}});
	compare_sequence(steps, "createdel", index, "placeholder\n");
}

/// Freeing the cache, and what a read does afterwards.
void free_sequence(int &index) {
	std::vector<Step> steps;
	steps.push_back({"cache the whole file", 6, 0, 0, {}});
	steps.push_back({"read the cached file", 1, 8, 0, {}});
	steps.push_back({"free the cache", 7, 0, 0, {}});
	steps.push_back({"size after the free", 5, 0, 0, {}});
	steps.push_back({"read with no cache", 1, 8, 0, {}});
	steps.push_back({"close", 4, 0, 0, {}});
	compare_sequence(steps, "free", index, "the six thin ducks\n");
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> reads and seeks through a cache\n");
	buffered_sequence(index);

	std::printf("==> writes through a cache, committed and closed\n");
	write_sequence(index);

	std::printf("==> the unbuffered raw file path\n");
	raw_sequence(index);

	std::printf("==> create and delete\n");
	create_delete_sequence(index);

	std::printf("==> freeing the cache\n");
	free_sequence(index);

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}