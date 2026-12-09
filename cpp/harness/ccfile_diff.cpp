// Differential test: CCFileClass from REDALERT/CCFILE.CPP vs the cpp2rust
// translation.
//
// The unit is the mixfile-aware file object. Both halves are driven through the
// same sequence -- availability, open, size, read, seek, position, bias,
// close -- over the same files, and every return value and byte is compared.
//
// The coverage is the four routes:
//
//   * a plain file falls through to the base and reads from disk;
//   * a resident mixfile member (the extraction's ``MIX!`` probe) is copied out
//     of RAM, with the virtual position advancing and the read clamped;
//   * a member of a mixfile on disk (``MIXDISK!`` plus the archive path) opens
//     the archive, keeps the requested name, biases into `[4, 4+8)` and reads
//     the payload;
//   * a name in no mixfile reports absent, sizes to 0 and fails to open.
//
// The date/time recursion and the ten-slot compatibility shim are driven too.
//
// Both halves compile the same extraction, `cpp/extracted/ccfile`, whose
// `MixFileClass::Offset` is the synthetic probe documented in `ccfilestub.h`.
// The base (`CDFileClass`) is spelled over stdio there, non-virtual and inline,
// so the module's qualified base calls resolve.
//
// Build/run manually (the crate must be in the workspace already built as a
// release staticlib):
//
//   clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/ccfile -Icpp/win32shim \
//     cpp/harness/ccfile_diff.cpp cpp/extracted/ccfile/ccfile.cpp \
//     cpp/extracted/ccfile/ccfilestub.cpp rust/target/release/libcnc_ccfile.a \
//     -lpthread -ldl -lm -o /tmp/cnc_ccfile_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>
#include <vector>
#include <unistd.h>

#define private public
#define protected public
#include "ccfile.h"
#undef private
#undef protected

// The module's backward-compatibility shim, which lives in the same TU.
extern int Open_File(char const *file_name, int mode);
extern void Close_File(int handle);
extern int32_t Read_File(int handle, void *buf, uint32_t bytes);
extern int32_t Write_File(int handle, void const *buf, uint32_t bytes);
extern int Find_File(char const *file_name);
extern uint32_t File_Size(int handle);
extern uint32_t Seek_File(int handle, int32_t offset, int starting);

// C ABI of the Rust translation.
extern "C" {
void *cnc_ccfile_create();
void *cnc_ccfile_create_named(char const *filename);
void cnc_ccfile_destroy(void *handle);
int cnc_ccfile_is_resident(void const *handle);
int cnc_ccfile_is_available(void *handle, int forced);
int cnc_ccfile_is_open(void const *handle);
int cnc_ccfile_open(void *handle, int rights);
int cnc_ccfile_open_named(void *handle, char const *filename, int rights);
int cnc_ccfile_read(void *handle, void *out, int len);
int cnc_ccfile_seek(void *handle, int pos, int dir);
int cnc_ccfile_size(void *handle);
void cnc_ccfile_close(void *handle);
int cnc_ccfile_file_name(void const *handle, char *out, int capacity);
int cnc_ccfile_get_date_time(void *handle);
int cnc_ccfile_set_date_time(void *handle, unsigned datetime);
void cnc_ccfile_bias(void const *handle, int *start, int *length);
int cnc_ccfile_position(void const *handle);
int cnc_ccfile_open_file(char const *file_name, int mode);
void cnc_ccfile_close_file(int handle);
int cnc_ccfile_read_file(int handle, void *buf, unsigned bytes);
int cnc_ccfile_find_file(char const *file_name);
unsigned cnc_ccfile_file_size(int handle);
unsigned cnc_ccfile_seek_file(int handle, int offset, int starting);
}

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, char const *what, char const *detail = "") {
	checks++;
	if (!ok) {
		std::printf("FAIL %s %s\n", what, detail);
		failures++;
	}
}

void check_int(int cpp, int rust, char const *what) {
	checks++;
	if (cpp != rust) {
		std::printf("FAIL %s: cpp=%d rust=%d\n", what, cpp, rust);
		failures++;
	}
}

std::string temp_dir(char const *tag) {
	char buf[512];
	std::snprintf(buf, sizeof(buf), "/tmp/cnc_ccfile_diff_%s_%d", tag, (int)getpid());
	std::string cmd = "rm -rf '";
	cmd += buf;
	cmd += "' && mkdir -p '";
	cmd += buf;
	cmd += "'";
	if (std::system(cmd.c_str()) != 0) {
		std::printf("FAIL setup %s\n", tag);
		failures++;
	}
	return std::string(buf);
}

void write_file(std::string const &path, char const *bytes, int len) {
	FILE *f = std::fopen(path.c_str(), "wb");
	if (!f) { std::printf("FAIL open %s\n", path.c_str()); failures++; return; }
	std::fwrite(bytes, 1, (size_t)len, f);
	std::fclose(f);
}

int read_bytes(void *handle, std::vector<uint8_t> &out, int len) {
	out.assign((size_t)len, 0);
	int n = cnc_ccfile_read(handle, out.data(), len);
	if (n < 0) n = 0;
	out.resize((size_t)n);
	return n;
}

/// The plain-file route: `CCFILE.CPP:498-503` then the base.
void drive_plain(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string a = dir + "/a.bin";
	std::string b = dir + "/b.bin";
	write_file(a, "abcdefgh", 8);
	write_file(b, "abcdefgh", 8);

	CCFileClass cpp(a.c_str());
	void *rust = cnc_ccfile_create_named(b.c_str());

	check_int(cpp.Is_Resident(), cnc_ccfile_is_resident(rust), "plain resident");
	check_int(cpp.Is_Available(0), cnc_ccfile_is_available(rust, 0), "plain available");
	check_int(cpp.Open(READ), cnc_ccfile_open(rust, READ), "plain open");
	check_int(cpp.Is_Open(), cnc_ccfile_is_open(rust), "plain is open");
	check_int((int)cpp.Size(), cnc_ccfile_size(rust), "plain size");

	std::vector<uint8_t> cpp_bytes(8), rust_bytes;
	int cpp_n = cpp.Read(cpp_bytes.data(), 8);
	int rust_n = read_bytes(rust, rust_bytes, 8);
	check_int(cpp_n, rust_n, "plain read n");
	check(cpp_bytes == rust_bytes, "plain read bytes");

	check_int((int)cpp.Seek(2, SEEK_SET), cnc_ccfile_seek(rust, 2, SEEK_SET),
	          "plain seek");
	std::vector<uint8_t> cpp_two(2), rust_two;
	cpp_n = cpp.Read(cpp_two.data(), 2);
	rust_n = read_bytes(rust, rust_two, 2);
	check_int(cpp_n, rust_n, "plain read2 n");
	check(cpp_two == rust_two, "plain read2 bytes");

	cpp.Close();
	cnc_ccfile_close(rust);
	check_int(cpp.Is_Open(), cnc_ccfile_is_open(rust), "plain closed");
	cnc_ccfile_destroy(rust);
}

/// The resident-member route: `CCFILE.CPP:219-234`, `:257-279`, `:466-468`.
void drive_resident() {
	CCFileClass cpp("MIX!member");
	void *rust = cnc_ccfile_create_named("MIX!member");

	check_int(cpp.Is_Available(0), cnc_ccfile_is_available(rust, 0),
	          "resident available");
	check_int(cpp.Open(READ), cnc_ccfile_open(rust, READ), "resident open");
	check_int(cpp.Is_Resident(), cnc_ccfile_is_resident(rust), "resident flag");
	check_int(cpp.Is_Open(), cnc_ccfile_is_open(rust), "resident is open");
	check_int((int)cpp.Size(), cnc_ccfile_size(rust), "resident size");

	std::vector<uint8_t> cpp_all(16), rust_all;
	int cpp_n = cpp.Read(cpp_all.data(), 16);
	int rust_n = read_bytes(rust, rust_all, 16);
	check_int(cpp_n, rust_n, "resident read n");
	check(cpp_all == rust_all, "resident read bytes");

	std::vector<uint8_t> cpp_none(4), rust_none;
	check_int(cpp.Read(cpp_none.data(), 4), read_bytes(rust, rust_none, 4),
	          "resident read at end");

	check_int((int)cpp.Seek(0, SEEK_SET), cnc_ccfile_seek(rust, 0, SEEK_SET),
	          "resident seek set");
	check_int((int)cpp.Seek(2, SEEK_CUR), cnc_ccfile_seek(rust, 2, SEEK_CUR),
	          "resident seek cur");
	check_int((int)cpp.Seek(0, SEEK_END), cnc_ccfile_seek(rust, 0, SEEK_END),
	          "resident seek end");
	check_int((int)cpp.Seek(100, SEEK_SET), cnc_ccfile_seek(rust, 100, SEEK_SET),
	          "resident seek clamp");
	check_int(cpp.Position, cnc_ccfile_position(rust), "resident position");

	cpp.Close();
	cnc_ccfile_close(rust);
	cnc_ccfile_destroy(rust);
}

/// The mixfile-on-disk route: `CCFILE.CPP:456-470`.
void drive_disk_mix(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string archive = dir + "/ARCHIVE.MIX";
	write_file(archive, "HDR!PAYLOAD!", 12);
	std::string requested = std::string("MIXDISK!") + archive;

	CCFileClass cpp(requested.c_str());
	void *rust = cnc_ccfile_create_named(requested.c_str());

	check_int(cpp.Is_Available(0), cnc_ccfile_is_available(rust, 0),
	          "diskmix available");
	check_int(cpp.Open(READ), cnc_ccfile_open(rust, READ), "diskmix open");
	check_int(cpp.Is_Resident(), cnc_ccfile_is_resident(rust), "diskmix resident");
	check_int(cpp.Is_Open(), cnc_ccfile_is_open(rust), "diskmix is open");
	check_int((int)cpp.Size(), cnc_ccfile_size(rust), "diskmix size");

	int cpp_start = 0, cpp_len = 0, rust_start = 0, rust_len = 0;
	cnc_ccfile_bias(rust, &rust_start, &rust_len);
	cpp_start = cpp.BiasStart;
	cpp_len = cpp.BiasLength;
	check_int(cpp_start, rust_start, "diskmix bias start");
	check_int(cpp_len, rust_len, "diskmix bias length");
	check_int(cpp.Position, cnc_ccfile_position(rust), "diskmix position");

	std::vector<uint8_t> cpp_bytes(8), rust_bytes;
	int cpp_n = cpp.Read(cpp_bytes.data(), 8);
	int rust_n = read_bytes(rust, rust_bytes, 8);
	check_int(cpp_n, rust_n, "diskmix read n");
	check(cpp_bytes == rust_bytes, "diskmix read bytes");

	char cpp_name[512], rust_name[512];
	std::snprintf(cpp_name, sizeof(cpp_name), "%s", cpp.File_Name());
	int got = cnc_ccfile_file_name(rust, rust_name, sizeof(rust_name));
	check(got > 0, "diskmix rust name");
	check(std::strcmp(cpp_name, rust_name) == 0, "diskmix name restored");

	cpp.Close();
	cnc_ccfile_close(rust);
	cnc_ccfile_destroy(rust);
}

/// A name in no mixfile: absent, size 0, open fails (`CCFILE.CPP:305-309`).
void drive_unknown(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string missing = dir + "/nothere.bin";
	CCFileClass cpp(missing.c_str());
	void *rust = cnc_ccfile_create_named(missing.c_str());

	check_int(cpp.Is_Available(0), cnc_ccfile_is_available(rust, 0),
	          "unknown available");
	check_int((int)cpp.Size(), cnc_ccfile_size(rust), "unknown size");
	check_int(cpp.Open(READ), cnc_ccfile_open(rust, READ), "unknown open");
	check_int(cpp.Is_Open(), cnc_ccfile_is_open(rust), "unknown is open");
	cnc_ccfile_destroy(rust);
}

/// The nested-archive date/time recursion (`CCFILE.CPP:517-568`) and the
/// ten-slot compatibility shim (`:590-660`).
void drive_shim_and_time(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string file = dir + "/compat.bin";
	write_file(file, "01234567", 8);

	{
		CCFileClass cpp("MIX!dt");
		void *rust = cnc_ccfile_create_named("MIX!dt");
		check_int((int)cpp.Get_Date_Time(), (int)cnc_ccfile_get_date_time(rust),
		          "Get_Date_Time");
		check_int(cpp.Set_Date_Time(0x1234), cnc_ccfile_set_date_time(rust, 0x1234),
		          "Set_Date_Time");
		cnc_ccfile_destroy(rust);
	}

	check_int(Find_File(file.c_str()), cnc_ccfile_find_file(file.c_str()),
	          "Find_File");
	int cpp_h = Open_File(file.c_str(), READ);
	int rust_h = cnc_ccfile_open_file(file.c_str(), READ);
	check_int(cpp_h, rust_h, "Open_File index");
	check_int((int)File_Size(cpp_h), (int)cnc_ccfile_file_size(rust_h),
	          "File_Size");
	std::vector<uint8_t> cpp_buf(4), rust_buf(4);
	int cpp_n = (int)Read_File(cpp_h, cpp_buf.data(), 4);
	int rust_n = cnc_ccfile_read_file(rust_h, rust_buf.data(), 4);
	check_int(cpp_n, rust_n, "Read_File n");
	check(cpp_buf == rust_buf, "Read_File bytes");
	check_int((int)Seek_File(cpp_h, 4, SEEK_SET),
	          (int)cnc_ccfile_seek_file(rust_h, 4, SEEK_SET), "Seek_File");
	Close_File(cpp_h);
	cnc_ccfile_close_file(rust_h);
	check_int((int)File_Size(cpp_h), (int)cnc_ccfile_file_size(rust_h),
	          "closed slot");
}

} // namespace

int main() {
	drive_plain("plain");
	drive_resident();
	drive_disk_mix("diskmix");
	drive_unknown("unknown");
	drive_shim_and_time("shim");

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("%d checks, %d failures\n", checks, failures);
	return 1;
}
