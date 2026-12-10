// Differential test: `BufferPipe`/`FilePipe` from REDALERT/XPIPE.CPP
// vs the cpp2rust translation (`rust/cnc_xpipe`).
//
// The C++ side is the shipped `XPIPE.CPP` over the closure in
// `cpp/extracted/xpipe` (`Pipe`, `Buffer`, and `xstub.h`'s POSIX
// `FileClass`); the Rust side is the standalone `cnc_xpipe` crate.
// Both are driven with the same buffers, sources and file operations,
// and the harness compares returns, `Index`, `HasOpened`, buffer
// contents and the bytes that reached the files, then pins the
// shipped behaviour on the C++ side:
//
//   `BufferPipe::Put` copies `min(slen, size - Index)` (unclamped when
//   the declared size is 0), advances `Index` and returns the count,
//   else 0 (`XPIPE.CPP:67-88`); `FilePipe::Put` opens the file for
//   writing on first use and leaves it open, returning the write
//   count, else 0 (`XPIPE.CPP:152-163`); `FilePipe::End` flushes the
//   chain (0 unchained) then closes what `Put` opened
//   (`XPIPE.CPP:124-132`); `~FilePipe` closes and forgets the file
//   (`XPIPE.CPP:95-102`).
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/xpipe -isystem cpp/win32shim \
//     cpp/harness/xpipe_diff.cpp cpp/extracted/xpipe/xpipe.cpp \
//     cpp/extracted/xpipe/pipe.cpp cpp/extracted/xpipe/buff.cpp \
//     rust/target/release/libcnc_xpipe.a -lpthread -ldl -lm \
//     -o /tmp/cnc_xpipe_diff && /tmp/cnc_xpipe_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>

#define private public
#define protected public
#include "xpipe.h"
#undef private
#undef protected

extern "C" {
void *cnc_xpipe_buffer_create(void *ptr, int32_t size);
void *cnc_xpipe_buffer_create_alloc(int32_t size);
void cnc_xpipe_buffer_destroy(void *buffer);
int cnc_xpipe_buffer_is_valid(const void *buffer);
int32_t cnc_xpipe_buffer_get_size(const void *buffer);
void *cnc_xpipe_buffer_pipe_create(void *ptr, int length);
void *cnc_xpipe_buffer_pipe_create_buffer(const void *buffer);
void cnc_xpipe_buffer_pipe_destroy(void *pipe);
int cnc_xpipe_buffer_pipe_is_valid(void *pipe);
int cnc_xpipe_buffer_pipe_put(void *pipe, const void *source, int slen);
int cnc_xpipe_buffer_pipe_index(const void *pipe);
void *cnc_xpipe_file_create(const char *name);
void cnc_xpipe_file_destroy(void *file);
int cnc_xpipe_file_is_open(const void *file);
void cnc_xpipe_file_close(void *file);
void *cnc_xpipe_file_pipe_create(void *file);
void cnc_xpipe_file_pipe_destroy(void *pipe);
int cnc_xpipe_file_pipe_valid_file(void *pipe);
int cnc_xpipe_file_pipe_has_opened(const void *pipe);
int cnc_xpipe_file_pipe_put(void *pipe, const void *source, int slen);
int cnc_xpipe_file_pipe_end(void *pipe);
}

static int Failures;
static int Checks;

#define CHECK(cond, ...) \
	do { \
		Checks++; \
		if (!(cond)) { \
			Failures++; \
			std::printf("FAIL %s:%d: ", __FILE__, __LINE__); \
			std::printf(__VA_ARGS__); \
			std::printf("\n"); \
		} \
	} while (0)

static std::string ReadFile(const char *path)
{
	FILE *f = std::fopen(path, "rb");
	if (!f)
		return "<missing>";
	std::string out;
	char buf[256];
	size_t n;
	while ((n = std::fread(buf, 1, sizeof(buf), f)) > 0)
		out.append(buf, n);
	std::fclose(f);
	return out;
}

int main()
{
	/* --- BufferPipe over a caller buffer --- */
	{
		char cpp_backing[16];
		char rs_backing[16];
		std::memset(cpp_backing, 0, sizeof(cpp_backing));
		std::memset(rs_backing, 0, sizeof(rs_backing));
		BufferPipe cpp_pipe(cpp_backing, 16);
		void *rs_pipe = cnc_xpipe_buffer_pipe_create(rs_backing, 16);

		CHECK(cpp_pipe.Is_Valid() && cnc_xpipe_buffer_pipe_is_valid(rs_pipe) != 0,
			"buffer pipe valid cpp=%d", cpp_pipe.Is_Valid() ? 1 : 0);
		CHECK(cpp_pipe.Index == 0 && cnc_xpipe_buffer_pipe_index(rs_pipe) == 0,
			"buffer pipe index0 cpp=%d", cpp_pipe.Index);

		int cpp_ret = cpp_pipe.Put("hello", 5);
		int rs_ret = cnc_xpipe_buffer_pipe_put(rs_pipe, "hello", 5);
		CHECK(cpp_ret == rs_ret && cpp_ret == 5,
			"put hello cpp=%d rs=%d", cpp_ret, rs_ret);
		CHECK(std::memcmp(cpp_backing, rs_backing, sizeof(cpp_backing)) == 0,
			"backing after hello differs");
		CHECK(cpp_pipe.Index == cnc_xpipe_buffer_pipe_index(rs_pipe) &&
				cpp_pipe.Index == 5,
			"index after hello cpp=%d", cpp_pipe.Index);

		char big[32];
		std::memset(big, 'X', sizeof(big));
		cpp_ret = cpp_pipe.Put(big, 32);
		rs_ret = cnc_xpipe_buffer_pipe_put(rs_pipe, big, 32);
		CHECK(cpp_ret == rs_ret && cpp_ret == 11,
			"put overflow cpp=%d rs=%d want 11", cpp_ret, rs_ret);
		CHECK(std::memcmp(cpp_backing, rs_backing, sizeof(cpp_backing)) == 0,
			"backing after overflow differs");
		CHECK(cpp_pipe.Index == 16 && cnc_xpipe_buffer_pipe_index(rs_pipe) == 16,
			"index full cpp=%d", cpp_pipe.Index);

		cpp_ret = cpp_pipe.Put("more", 4);
		rs_ret = cnc_xpipe_buffer_pipe_put(rs_pipe, "more", 4);
		CHECK(cpp_ret == rs_ret && cpp_ret == 0,
			"put full cpp=%d rs=%d want 0", cpp_ret, rs_ret);

		cpp_ret = cpp_pipe.Put(NULL, 4);
		rs_ret = cnc_xpipe_buffer_pipe_put(rs_pipe, NULL, 4);
		CHECK(cpp_ret == rs_ret && cpp_ret == 0,
			"put null src cpp=%d rs=%d want 0", cpp_ret, rs_ret);
		cpp_ret = cpp_pipe.Put("x", 0);
		rs_ret = cnc_xpipe_buffer_pipe_put(rs_pipe, "x", 0);
		CHECK(cpp_ret == rs_ret && cpp_ret == 0,
			"put zero len cpp=%d rs=%d want 0", cpp_ret, rs_ret);
		cpp_ret = cpp_pipe.Put("x", -3);
		rs_ret = cnc_xpipe_buffer_pipe_put(rs_pipe, "x", -3);
		CHECK(cpp_ret == rs_ret && cpp_ret == 0,
			"put neg len cpp=%d rs=%d want 0", cpp_ret, rs_ret);
		CHECK(cpp_pipe.Index == 16 && cnc_xpipe_buffer_pipe_index(rs_pipe) == 16,
			"index after rejects cpp=%d", cpp_pipe.Index);

		/* The C++ pipe is a stack object, destroyed at scope exit. */
		cnc_xpipe_buffer_pipe_destroy(rs_pipe);
	}

	/* --- BufferPipe over a Buffer object --- */
	{
		char cpp_backing[8];
		char rs_backing[8];
		std::memset(cpp_backing, 0, sizeof(cpp_backing));
		std::memset(rs_backing, 0, sizeof(rs_backing));
		Buffer cpp_buffer(cpp_backing, 8);
		void *rs_buffer = cnc_xpipe_buffer_create(rs_backing, 8);
		CHECK(cpp_buffer.Is_Valid() && cnc_xpipe_buffer_is_valid(rs_buffer) != 0,
			"buffer valid");
		CHECK(cpp_buffer.Get_Size() == cnc_xpipe_buffer_get_size(rs_buffer) &&
				cpp_buffer.Get_Size() == 8,
			"buffer size cpp=%ld", (long)cpp_buffer.Get_Size());

		BufferPipe cpp_pipe(cpp_buffer);
		void *rs_pipe = cnc_xpipe_buffer_pipe_create_buffer(rs_buffer);
		int cpp_ret = cpp_pipe.Put("abc", 3);
		int rs_ret = cnc_xpipe_buffer_pipe_put(rs_pipe, "abc", 3);
		CHECK(cpp_ret == rs_ret && cpp_ret == 3,
			"buffer-obj put cpp=%d rs=%d", cpp_ret, rs_ret);
		CHECK(std::memcmp(cpp_backing, rs_backing, sizeof(cpp_backing)) == 0,
			"buffer-obj backing differs");
		cnc_xpipe_buffer_pipe_destroy(rs_pipe);
		cnc_xpipe_buffer_destroy(rs_buffer);
	}

	/* --- Zero-size buffer pipe: unclamped (XPIPE.CPP:75-79) --- */
	{
		char cpp_backing[16];
		char rs_backing[16];
		std::memset(cpp_backing, 0, sizeof(cpp_backing));
		std::memset(rs_backing, 0, sizeof(rs_backing));
		BufferPipe cpp_pipe(cpp_backing, 0);
		void *rs_pipe = cnc_xpipe_buffer_pipe_create(rs_backing, 0);
		int cpp_ret = cpp_pipe.Put("four", 4);
		int rs_ret = cnc_xpipe_buffer_pipe_put(rs_pipe, "four", 4);
		CHECK(cpp_ret == rs_ret && cpp_ret == 4,
			"zero-size put cpp=%d rs=%d want 4", cpp_ret, rs_ret);
		CHECK(std::memcmp(cpp_backing, rs_backing, sizeof(cpp_backing)) == 0,
			"zero-size backing differs");
		CHECK(cpp_pipe.Index == 4 && cnc_xpipe_buffer_pipe_index(rs_pipe) == 4,
			"zero-size index cpp=%d", cpp_pipe.Index);
		cnc_xpipe_buffer_pipe_destroy(rs_pipe);
	}

	/* --- Invalid buffer pipe --- */
	{
		BufferPipe cpp_pipe(NULL, 0);
		void *rs_pipe = cnc_xpipe_buffer_pipe_create(NULL, 0);
		CHECK(!cpp_pipe.Is_Valid() && cnc_xpipe_buffer_pipe_is_valid(rs_pipe) == 0,
			"invalid buffer pipe valid");
		int cpp_ret = cpp_pipe.Put("x", 1);
		int rs_ret = cnc_xpipe_buffer_pipe_put(rs_pipe, "x", 1);
		CHECK(cpp_ret == rs_ret && cpp_ret == 0,
			"invalid put cpp=%d rs=%d want 0", cpp_ret, rs_ret);
		cnc_xpipe_buffer_pipe_destroy(rs_pipe);
	}

	/* --- FilePipe --- */
	{
		const char *cpp_path = "/tmp/cnc_xpipe_diff_cpp.txt";
		const char *rs_path = "/tmp/cnc_xpipe_diff_rs.txt";
		std::remove(cpp_path);
		std::remove(rs_path);

		FileClass cpp_file(cpp_path);
		void *rs_file = cnc_xpipe_file_create(rs_path);
		CHECK(cpp_file.Is_Open() == 0 && cnc_xpipe_file_is_open(rs_file) == 0,
			"file initially closed");

		FilePipe cpp_pipe(&cpp_file);
		void *rs_pipe = cnc_xpipe_file_pipe_create(rs_file);
		CHECK(cpp_pipe.Valid_File() && cnc_xpipe_file_pipe_valid_file(rs_pipe) != 0,
			"file pipe valid");
		CHECK(!cpp_pipe.HasOpened && cnc_xpipe_file_pipe_has_opened(rs_pipe) == 0,
			"file pipe hasopened initially");

		int cpp_ret = cpp_pipe.Put(NULL, 3);
		int rs_ret = cnc_xpipe_file_pipe_put(rs_pipe, NULL, 3);
		CHECK(cpp_ret == rs_ret && cpp_ret == 0,
			"file put null cpp=%d rs=%d", cpp_ret, rs_ret);
		cpp_ret = cpp_pipe.Put("x", 0);
		rs_ret = cnc_xpipe_file_pipe_put(rs_pipe, "x", 0);
		CHECK(cpp_ret == rs_ret && cpp_ret == 0,
			"file put zero cpp=%d rs=%d", cpp_ret, rs_ret);
		CHECK(!cpp_pipe.HasOpened && cnc_xpipe_file_pipe_has_opened(rs_pipe) == 0 &&
				cpp_file.Is_Open() == 0 && cnc_xpipe_file_is_open(rs_file) == 0,
			"file pipe still closed after rejects");

		cpp_ret = cpp_pipe.Put("first", 5);
		rs_ret = cnc_xpipe_file_pipe_put(rs_pipe, "first", 5);
		CHECK(cpp_ret == rs_ret && cpp_ret == 5,
			"file put first cpp=%d rs=%d", cpp_ret, rs_ret);
		CHECK(cpp_pipe.HasOpened && cnc_xpipe_file_pipe_has_opened(rs_pipe) != 0,
			"file pipe opened by put");
		CHECK(cpp_file.Is_Open() != 0 && cnc_xpipe_file_is_open(rs_file) != 0,
			"file open after put");

		cpp_ret = cpp_pipe.Put("-second", 7);
		rs_ret = cnc_xpipe_file_pipe_put(rs_pipe, "-second", 7);
		CHECK(cpp_ret == rs_ret && cpp_ret == 7,
			"file put second cpp=%d rs=%d", cpp_ret, rs_ret);

		cpp_ret = cpp_pipe.End();
		rs_ret = cnc_xpipe_file_pipe_end(rs_pipe);
		CHECK(cpp_ret == rs_ret && cpp_ret == 0,
			"file end cpp=%d rs=%d want 0", cpp_ret, rs_ret);
		CHECK(!cpp_pipe.HasOpened && cnc_xpipe_file_pipe_has_opened(rs_pipe) == 0,
			"file pipe closed by end");
		CHECK(cpp_file.Is_Open() == 0 && cnc_xpipe_file_is_open(rs_file) == 0,
			"file closed after end");

		std::string cpp_contents = ReadFile(cpp_path);
		std::string rs_contents = ReadFile(rs_path);
		CHECK(cpp_contents == rs_contents && cpp_contents == "first-second",
			"file contents cpp=%s rs=%s", cpp_contents.c_str(), rs_contents.c_str());

		/* A fresh Put after End reopens for writing, truncating. */
		cpp_ret = cpp_pipe.Put("!", 1);
		rs_ret = cnc_xpipe_file_pipe_put(rs_pipe, "!", 1);
		CHECK(cpp_ret == rs_ret && cpp_ret == 1,
			"file put bang cpp=%d rs=%d", cpp_ret, rs_ret);
		CHECK(cpp_pipe.HasOpened && cnc_xpipe_file_pipe_has_opened(rs_pipe) != 0,
			"file pipe reopened by bang put");
		std::string cpp_contents2 = ReadFile(cpp_path);
		std::string rs_contents2 = ReadFile(rs_path);
		CHECK(cpp_contents2 == rs_contents2 && cpp_contents2 == "!",
			"file contents2 cpp=%s rs=%s want !", cpp_contents2.c_str(), rs_contents2.c_str());
		cnc_xpipe_file_pipe_destroy(rs_pipe);
		CHECK(cnc_xpipe_file_is_open(rs_file) == 0,
			"rs file closed by pipe destroy");

		cnc_xpipe_file_destroy(rs_file);
		std::remove(cpp_path);
		std::remove(rs_path);
	}

	/* --- ~FilePipe closes what Put opened --- */
	{
		const char *cpp_path = "/tmp/cnc_xpipe_diff_cpp2.txt";
		const char *rs_path = "/tmp/cnc_xpipe_diff_rs2.txt";
		std::remove(cpp_path);
		std::remove(rs_path);
		FileClass cpp_file(cpp_path);
		void *rs_file = cnc_xpipe_file_create(rs_path);
		FilePipe *cpp_pipe = new FilePipe(&cpp_file);
		void *rs_pipe = cnc_xpipe_file_pipe_create(rs_file);
		int cpp_ret = cpp_pipe->Put("data", 4);
		int rs_ret = cnc_xpipe_file_pipe_put(rs_pipe, "data", 4);
		CHECK(cpp_ret == rs_ret && cpp_ret == 4,
			"dtor put cpp=%d rs=%d", cpp_ret, rs_ret);
		CHECK(cpp_pipe->HasOpened && cnc_xpipe_file_pipe_has_opened(rs_pipe) != 0,
			"dtor pipe opened");
		CHECK(cpp_file.Is_Open() != 0 && cnc_xpipe_file_is_open(rs_file) != 0,
			"dtor file open before destroy");
		delete cpp_pipe;
		cnc_xpipe_file_pipe_destroy(rs_pipe);
		CHECK(cpp_file.Is_Open() == 0 && cnc_xpipe_file_is_open(rs_file) == 0,
			"dtor file closed after destroy");
		std::string cpp_contents = ReadFile(cpp_path);
		std::string rs_contents = ReadFile(rs_path);
		CHECK(cpp_contents == rs_contents && cpp_contents == "data",
			"dtor contents cpp=%s rs=%s", cpp_contents.c_str(), rs_contents.c_str());
		cnc_xpipe_file_destroy(rs_file);
		std::remove(cpp_path);
		std::remove(rs_path);
	}

	/* --- FilePipe over a null file --- */
	{
		FilePipe cpp_pipe(NULL);
		void *rs_pipe = cnc_xpipe_file_pipe_create(NULL);
		CHECK(!cpp_pipe.Valid_File() && cnc_xpipe_file_pipe_valid_file(rs_pipe) == 0,
			"null file pipe valid");
		int cpp_ret = cpp_pipe.Put("x", 1);
		int rs_ret = cnc_xpipe_file_pipe_put(rs_pipe, "x", 1);
		CHECK(cpp_ret == rs_ret && cpp_ret == 0,
			"null file put cpp=%d rs=%d want 0", cpp_ret, rs_ret);
		cpp_ret = cpp_pipe.End();
		rs_ret = cnc_xpipe_file_pipe_end(rs_pipe);
		CHECK(cpp_ret == rs_ret && cpp_ret == 0,
			"null file end cpp=%d rs=%d want 0", cpp_ret, rs_ret);
		cnc_xpipe_file_pipe_destroy(rs_pipe);
	}

	std::printf("%s: %d checks, %d failures\n", Failures ? "FAIL" : "PASS", Checks, Failures);
	return Failures ? 1 : 0;
}
