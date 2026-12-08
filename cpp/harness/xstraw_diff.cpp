// Differential test: BufferStraw/FileStraw and BufferPipe/FilePipe from
// REDALERT/XSTRAW.CPP and REDALERT/XPIPE.CPP vs the cpp2rust translation.
//
// Four classes that adapt the stream layer to a concrete source: a straw and a
// pipe over an in-memory Buffer, and a straw and a pipe over a FileClass.
//
// Both halves are driven over *copies* of the same file, so neither side can
// observe the other's writes, and every return value is compared. The files on
// disk are compared byte for byte at the end.
//
// The interesting coverage is where the stream layer and the source disagree:
//
//   * a short read at the end of the buffer, and a write truncated by the room
//     left in it -- `BufferStraw`/`BufferPipe` clamp only when `Get_Size()` is
//     non-zero, so a zero-length buffer is the one case that is *not* driven
//     (see the comment in `rust/cnc_xstraw/tests/parity.rs`);
//   * a straw over a file that opens it once and leaves it open: `FileStraw::Get`
//     never closes, and only the destructor releases the handle `Put` opened;
//   * a pipe whose `Put` opens the file and leaves it open, and whose `End` and
//     destructor release it;
//   * a pipe over a file the *caller* opened, where `HasOpened` is clear and
//     nothing closes it;
//   * `FilePipe::End` calling `Pipe::End` -- the one member that exists to
//     intercept the traffic, where a `self.End()` lowering is infinite recursion.
//
// The `File` halves are what this closure exists for: `wwfile.h`'s `FileClass` is
// a pure abstract base with no bodies, so it was the original E0038 blocker, and
// `xstub.h` spells it over stdio non-virtual so cpp2rust emits it and the
// module's `File->Read(...)`/`File->Open(...)` calls resolve. Both halves compile
// that same extraction, so what is compared is the four classes' own logic, with
// the file layer shared.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>
#include <vector>

#include "xstraw.h"
#include "xpipe.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_xstraw_buffer_straw(void const *buffer, int len);
void cnc_xstraw_buffer_straw_destroy(void *handle);
int cnc_xstraw_buffer_straw_is_valid(void const *handle);
int cnc_xstraw_buffer_straw_get(void *handle, void *out, int len);

void *cnc_xstraw_buffer_pipe(void *buffer, int len);
void cnc_xstraw_buffer_pipe_destroy(void *handle);
int cnc_xstraw_buffer_pipe_is_valid(void const *handle);
int cnc_xstraw_buffer_pipe_put(void *handle, void const *src, int len);

void *cnc_xstraw_file_straw(void *file);
void cnc_xstraw_file_straw_destroy(void *handle);
int cnc_xstraw_file_straw_get(void *handle, void *out, int len);

void *cnc_xstraw_file_pipe(void *file);
void cnc_xstraw_file_pipe_destroy(void *handle);
int cnc_xstraw_file_pipe_put(void *handle, void const *src, int len);
int cnc_xstraw_file_pipe_end(void *handle);

void *cnc_xstraw_file_object(char const *filename);
void cnc_xstraw_file_object_destroy(void *handle);
int cnc_xstraw_file_object_is_available(void const *handle);
int cnc_xstraw_file_object_is_open(void const *handle);
int cnc_xstraw_file_object_open(void *handle, int rights);
int cnc_xstraw_file_object_read(void *handle, void *out, int len);
int cnc_xstraw_file_object_write(void *handle, void const *src, int len);
int cnc_xstraw_file_object_seek(void *handle, int pos, int dir);
int cnc_xstraw_file_object_size(void const *handle);
void cnc_xstraw_file_object_close(void *handle);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

#define READ_MODE	1
#define WRITE_MODE	2

/// Both sides over one sequence of steps against the *same* in-memory buffer,
/// comparing every return value and every byte each side produced.
///
/// The C++ side is handed the buffer read/write as it likes; the Rust side is
/// handed a copy, and the bytes it reports writing are compared afterwards.
void compare_memory(std::vector<char> &cpp_buf, std::vector<char> &rust_buf,
                    int &index) {
	// The C++ straw reads out of `cpp_buf`; the Rust straw out of `rust_buf`.
	Buffer cpp_buffer(cpp_buf.data(), (long)cpp_buf.size());
	Buffer rust_buffer(rust_buf.data(), (long)rust_buf.size());
	BufferStraw cpp_straw(cpp_buffer);
	void * rust_straw = cnc_xstraw_buffer_straw(rust_buf.data(), (int)rust_buf.size());

	// `BufferStraw::Is_Valid` is private in the shipped header, so the C++ side
	// cannot call it; the translation's own is pinned by the Rust test.

	std::vector<char> cout(64, 0), rout(64, 0);
	int c = cpp_straw.Get(cout.data(), 12);
	int r = cnc_xstraw_buffer_straw_get(rust_straw, rout.data(), 12);
	check(c == r, "both read 12 bytes", index++);
	check(memcmp(cout.data(), rout.data(), (c < 0 ? 0 : c)) == 0,
	      "and the bytes agree", index++);

	c = cpp_straw.Get(cout.data(), 200);
	r = cnc_xstraw_buffer_straw_get(rust_straw, rout.data(), 200);
	check(c == r, "both read the rest", index++);
	check(memcmp(cout.data(), rout.data(), (c < 0 ? 0 : c)) == 0,
	      "and the bytes agree", index++);

	c = cpp_straw.Get(cout.data(), 4);
	r = cnc_xstraw_buffer_straw_get(rust_straw, rout.data(), 4);
	check(c == r, "both find nothing left", index++);

	cnc_xstraw_buffer_straw_destroy(rust_straw);

	// The pipe half, over its own buffers.
	std::vector<char> cpipe(40, 0), rpipe(40, 0);
	Buffer cpbuf(cpipe.data(), (long)cpipe.size());
	Buffer rpbuf(rpipe.data(), (long)rpipe.size());
	BufferPipe cpp_pipe(cpbuf);
	void * rust_pipe = cnc_xstraw_buffer_pipe(rpipe.data(), (int)rpipe.size());

	// `BufferPipe::Is_Valid` is private in the shipped header too.

	const char * words = "hello world, this is a pipe";
	int wc = (int)strlen(words);
	int cp = cpp_pipe.Put(words, wc);
	int rp = cnc_xstraw_buffer_pipe_put(rust_pipe, words, wc);
	check(cp == rp, "both pipes wrote the same count", index++);
	check(cpipe == rpipe, "and the same bytes", index++);

	// A write that overruns.
	std::vector<char> big(200, 0x5A);
	cp = cpp_pipe.Put(big.data(), (int)big.size());
	rp = cnc_xstraw_buffer_pipe_put(rust_pipe, big.data(), (int)big.size());
	check(cp == rp, "both truncated the overrun the same way", index++);
	check(cpipe == rpipe, "and ring the same bytes", index++);

	cnc_xstraw_buffer_pipe_destroy(rust_pipe);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> a straw and a pipe over a buffer\n");
	{
		std::vector<char> cb(48), rb(48);
		for (int i = 0; i < 48; i++) { cb[i] = (char)(i * 5 + 1); rb[i] = (char)(i * 5 + 1); }
		compare_memory(cb, rb, index);
	}

	std::printf("==> a straw over a file\n");
	{
		const char * seed = "the six thin ducks across the road";
		std::string a = "/tmp/cnc_xstraw_a.bin";
		std::string b = "/tmp/cnc_xstraw_b.bin";
		FILE * fa = fopen(a.c_str(), "wb");
		FILE * fb = fopen(b.c_str(), "wb");
		fwrite(seed, 1, strlen(seed), fa);
		fwrite(seed, 1, strlen(seed), fb);
		fclose(fa);
		fclose(fb);

		FileClass ca(a.c_str());
		void * ca_r = cnc_xstraw_file_object(b.c_str());
		std::vector<char> cout(64, 0), rout(64, 0);

		{
			// The C++ straw is a stack object, so its destructor runs when this
			// scope ends -- which is *before* the state comparison below, the way
			// `FileStraw::Get`'s open and never-close needs it to be.
			FileStraw cpp_straw(&ca);
			void * rust_straw = cnc_xstraw_file_straw(ca_r);

			for (int pass = 0; pass < 3; pass++) {
				int c = cpp_straw.Get(cout.data(), 9);
				int r = cnc_xstraw_file_straw_get(rust_straw, rout.data(), 9);
				check(c == r, "both straws read 9", index);
				check(memcmp(cout.data(), rout.data(), (c < 0 ? 0 : c)) == 0,
				      "and the bytes agree", index);
				index++;
				// `FileStraw::Get` opens once and never closes, so `Is_Open` is
				// the shipped flag rather than something this drive changes.
				check(ca.Is_Open() == (cnc_xstraw_file_object_is_open(ca_r) != 0),
				      "and their files are in the same state", index++);
			}
			int c = cpp_straw.Get(cout.data(), 64);
			int r = cnc_xstraw_file_straw_get(rust_straw, rout.data(), 64);
			check(c == r, "both read whatever is left", index++);
			check(memcmp(cout.data(), rout.data(), (c < 0 ? 0 : c)) == 0,
			      "and the bytes agree", index++);

			cnc_xstraw_file_straw_destroy(rust_straw);
		}	// ~FileStraw closes what it opened

		check(ca.Is_Open() == (cnc_xstraw_file_object_is_open(ca_r) != 0),
		      "both closed what they opened", index++);
		cnc_xstraw_file_object_destroy(ca_r);

		// The two files must still hold the same bytes: neither side wrote.
		FILE * da = fopen(a.c_str(), "rb");
		FILE * db = fopen(b.c_str(), "rb");
		std::vector<char> ba, bb;
		int ch;
		while ((ch = fgetc(da)) != EOF) ba.push_back((char)ch);
		while ((ch = fgetc(db)) != EOF) bb.push_back((char)ch);
		check(ba == bb, "and the two files on disk agree", index++);
		fclose(da);
		fclose(db);
	}

	std::printf("==> a pipe into a file\n");
	{
		std::string a = "/tmp/cnc_xstraw_pa.bin";
		std::string b = "/tmp/cnc_xstraw_pb.bin";
		FILE * fa = fopen(a.c_str(), "wb"); fclose(fa);
		FILE * fb = fopen(b.c_str(), "wb"); fclose(fb);

		FileClass ca(a.c_str());
		FilePipe cpp_pipe(&ca);
		void * ca_r = cnc_xstraw_file_object(b.c_str());
		void * rust_pipe = cnc_xstraw_file_pipe(ca_r);

		// The first `Put` opens the file, and leaves it open.
		const char * first = "first write";
		int c = cpp_pipe.Put(first, (int)strlen(first));
		int r = cnc_xstraw_file_pipe_put(rust_pipe, first, (int)strlen(first));
		check(c == r, "both pipes wrote the same count", index++);
		check(ca.Is_Open() == (cnc_xstraw_file_object_is_open(ca_r) != 0),
		      "and both left the file open", index++);

		const char * second = "-and-a-second";
		c = cpp_pipe.Put(second, (int)strlen(second));
		r = cnc_xstraw_file_pipe_put(rust_pipe, second, (int)strlen(second));
		check(c == r, "both pipes wrote the second too", index++);

		// `End` releases the handle `Put` opened.
		c = cpp_pipe.End();
		r = cnc_xstraw_file_pipe_end(rust_pipe);
		check(c == r, "both pipes ended the same way", index++);
		check(ca.Is_Open() == (cnc_xstraw_file_object_is_open(ca_r) != 0),
		      "and both closed what Put opened", index++);

		cnc_xstraw_file_pipe_destroy(rust_pipe);

		// The two files must hold the same bytes.
		FILE * da = fopen(a.c_str(), "rb");
		FILE * db = fopen(b.c_str(), "rb");
		check(da != 0 && db != 0, "both files are readable", index++);
		if (da && db) {
			std::vector<char> ba, bb;
			int ch;
			while ((ch = fgetc(da)) != EOF) ba.push_back((char)ch);
			while ((ch = fgetc(db)) != EOF) bb.push_back((char)ch);
			check(ba == bb, "and hold the same bytes", index++);
		}
		if (da) fclose(da);
		if (db) fclose(db);
	}

	std::printf("==> a pipe over a file the caller opened\n");
	{
		std::string a = "/tmp/cnc_xstraw_ca.bin";
		std::string b = "/tmp/cnc_xstraw_cb.bin";
		const char * seed = "caller";
		FILE * fa = fopen(a.c_str(), "wb");
		FILE * fb = fopen(b.c_str(), "wb");
		fwrite(seed, 1, strlen(seed), fa);
		fwrite(seed, 1, strlen(seed), fb);
		fclose(fa);
		fclose(fb);

		FileClass ca(a.c_str());
		FilePipe cpp_pipe(&ca);
		void * ca_r = cnc_xstraw_file_object(b.c_str());
		void * rust_pipe = cnc_xstraw_file_pipe(ca_r);

		// The caller opens it first, so `HasOpened` is clear on both sides.
		int c = ca.Open(WRITE_MODE);
		int r = cnc_xstraw_file_object_open(ca_r, WRITE_MODE);
		check(c == r, "both callers opened the file", index++);

		const char * data = "xy";
		c = cpp_pipe.Put(data, 2);
		r = cnc_xstraw_file_pipe_put(rust_pipe, data, 2);
		check(c == r, "both pipes wrote", index++);
		check(ca.Is_Open() == (cnc_xstraw_file_object_is_open(ca_r) != 0),
		      "and both caller's files stayed open", index++);

		c = cpp_pipe.End();
		r = cnc_xstraw_file_pipe_end(rust_pipe);
		check(c == r, "both ended", index++);
		check(ca.Is_Open() == (cnc_xstraw_file_object_is_open(ca_r) != 0),
		      "and `End` closed neither, because `Put` did not open them", index++);

		cnc_xstraw_file_pipe_destroy(rust_pipe);
		ca.Close();
		cnc_xstraw_file_object_close(ca_r);

		FILE * da = fopen(a.c_str(), "rb");
		FILE * db = fopen(b.c_str(), "rb");
		std::vector<char> ba, bb;
		int ch;
		while ((ch = fgetc(da)) != EOF) ba.push_back((char)ch);
		while ((ch = fgetc(db)) != EOF) bb.push_back((char)ch);
		check(ba == bb, "and the two files on disk agree", index++);
		fclose(da);
		fclose(db);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}