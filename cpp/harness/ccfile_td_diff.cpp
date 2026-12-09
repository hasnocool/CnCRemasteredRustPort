// Differential test: CCFileClass from TIBERIANDAWN/CCFILE.CPP vs the cpp2rust
// translation.
//
// The Tiberian Dawn copy keeps the mixfile state in four explicit fields --
// `FromDisk`, `Pointer`, `Start`, `Position`, `Length`. Both halves are driven
// through the same sequence and every field, return value and byte is
// compared:
//
//   * a plain file falls through to the base and reads from disk;
//   * a resident member (the extraction's ``MIX!`` probe) sets `Pointer` and
//     `Length`, and `Read` copies out of RAM;
//   * a member of an archive on disk (``MIXDISK!`` plus the archive path) sets
//     `FromDisk` and `Start`, keeps the requested name, and reads by seeking
//     the archive to `Start + Position`;
//   * a name in no mixfile reports absent and sizes to 0;
//   * `Seek` clamps the virtual position, and `Close` clears the five fields;
//   * the ten-slot compatibility shim and `WWDOS_Shutdown`.
//
// Both halves compile the same extraction, `cpp/extracted/ccfile_td`, whose
// `MixFileClass::Offset` is the synthetic probe documented in
// `ccfilestub.h`; the base (`CDFileClass`) is spelled over stdio there.
//
// Build/run manually:
//
//   clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/ccfile_td -Icpp/win32shim \
//     cpp/harness/ccfile_td_diff.cpp cpp/extracted/ccfile_td/ccfile.cpp \
//     cpp/extracted/ccfile_td/ccfilestub.cpp \
//     rust/target/release/libcnc_ccfile_td.a \
//     -lpthread -ldl -lm -o /tmp/cnc_ccfile_td_diff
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

extern int Open_File(char const *file_name, int mode);
extern void Close_File(int handle);
extern int32_t Read_File(int handle, void *buf, uint32_t bytes);
extern int32_t Write_File(int handle, void const *buf, uint32_t bytes);
extern int Find_File(char const *file_name);
extern uint32_t File_Size(int handle);
extern uint32_t Seek_File(int handle, int32_t offset, int starting);
extern void WWDOS_Shutdown(void);

extern "C" {
void *cnc_ccfile_td_create_named(char const *filename);
void cnc_ccfile_td_destroy(void *handle);
int cnc_ccfile_td_is_available(void *handle, int forced);
int cnc_ccfile_td_is_open(void const *handle);
int cnc_ccfile_td_is_pointer_resident(void const *handle);
int cnc_ccfile_td_is_from_disk(void const *handle);
int cnc_ccfile_td_open(void *handle, int rights);
int cnc_ccfile_td_read(void *handle, void *out, int len);
int cnc_ccfile_td_seek(void *handle, int pos, int dir);
int cnc_ccfile_td_size(void *handle);
void cnc_ccfile_td_close(void *handle);
int cnc_ccfile_td_file_name(void const *handle, char *out, int capacity);
void cnc_ccfile_td_state(void const *handle, int *from_disk, void **pointer,
                         int *start, int *position, int *length);
void cnc_ccfile_td_bias(void const *handle, int *start, int *length);
int cnc_ccfile_td_open_file(char const *file_name, int mode);
void cnc_ccfile_td_close_file(int handle);
int cnc_ccfile_td_read_file(int handle, void *buf, unsigned bytes);
int cnc_ccfile_td_find_file(char const *file_name);
unsigned cnc_ccfile_td_file_size(int handle);
unsigned cnc_ccfile_td_seek_file(int handle, int offset, int starting);
void cnc_ccfile_td_wwdos_shutdown();
}

namespace {

int checks = 0;
int failures = 0;

void check_int(int cpp, int rust, char const *what) {
	checks++;
	if (cpp != rust) {
		std::printf("FAIL %s: cpp=%d rust=%d\n", what, cpp, rust);
		failures++;
	}
}

void check(bool ok, char const *what) {
	checks++;
	if (!ok) {
		std::printf("FAIL %s\n", what);
		failures++;
	}
}

std::string temp_dir(char const *tag) {
	char buf[512];
	std::snprintf(buf, sizeof(buf), "/tmp/cnc_ccfile_td_diff_%s_%d", tag,
	              (int)getpid());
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
	int n = cnc_ccfile_td_read(handle, out.data(), len);
	if (n < 0) n = 0;
	out.resize((size_t)n);
	return n;
}

/// Compare the five fields both sides keep.
void check_state(CCFileClass &cpp, void *rust, char const *what) {
	int rfd = 0, rs = 0, rp = 0, rl = 0;
	void *rptr = 0;
	cnc_ccfile_td_state(rust, &rfd, &rptr, &rs, &rp, &rl);
	check_int((int)cpp.FromDisk, rfd, what);
	check_int(cpp.Pointer == 0, rptr == 0, what);
	check_int(cpp.Start, rs, what);
	check_int(cpp.Position, rp, what);
	check_int(cpp.Length, rl, what);
}

void drive_plain(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string a = dir + "/a.bin";
	std::string b = dir + "/b.bin";
	write_file(a, "abcdefgh", 8);
	write_file(b, "abcdefgh", 8);

	CCFileClass cpp(a.c_str());
	void *rust = cnc_ccfile_td_create_named(b.c_str());

	check_int(cpp.Is_Available(0), cnc_ccfile_td_is_available(rust, 0),
	          "plain available");
	check_int(cpp.Open(READ), cnc_ccfile_td_open(rust, READ), "plain open");
	check_int(cpp.Is_Open(), cnc_ccfile_td_is_open(rust), "plain is open");
	check_int((int)cpp.Size(), cnc_ccfile_td_size(rust), "plain size");
	check_state(cpp, rust, "plain state");

	std::vector<uint8_t> cpp_bytes(8), rust_bytes;
	int cpp_n = cpp.Read(cpp_bytes.data(), 8);
	int rust_n = read_bytes(rust, rust_bytes, 8);
	check_int(cpp_n, rust_n, "plain read n");
	check(cpp_bytes == rust_bytes, "plain read bytes");
	check_int((int)cpp.Seek(2, SEEK_SET), cnc_ccfile_td_seek(rust, 2, SEEK_SET),
	          "plain seek");
	check_state(cpp, rust, "plain state after seek");
	cnc_ccfile_td_destroy(rust);
}

void drive_resident() {
	CCFileClass cpp("MIX!member");
	void *rust = cnc_ccfile_td_create_named("MIX!member");

	check_int(cpp.Is_Available(0), cnc_ccfile_td_is_available(rust, 0),
	          "resident available");
	check_int(cpp.Open(READ), cnc_ccfile_td_open(rust, READ), "resident open");
	check_int(cpp.Pointer != 0, cnc_ccfile_td_is_pointer_resident(rust),
	          "resident pointer");
	check_int(cpp.FromDisk, cnc_ccfile_td_is_from_disk(rust), "resident disk flag");
	check_int(cpp.Is_Open(), cnc_ccfile_td_is_open(rust), "resident is open");
	check_int((int)cpp.Size(), cnc_ccfile_td_size(rust), "resident size");
	check_state(cpp, rust, "resident state");

	std::vector<uint8_t> cpp_all(8), rust_all;
	int cpp_n = cpp.Read(cpp_all.data(), 8);
	int rust_n = read_bytes(rust, rust_all, 8);
	check_int(cpp_n, rust_n, "resident read n");
	check(cpp_all == rust_all, "resident read bytes");
	check_state(cpp, rust, "resident after read");

	check_int((int)cpp.Seek(0, SEEK_SET), cnc_ccfile_td_seek(rust, 0, SEEK_SET),
	          "resident seek set");
	check_int((int)cpp.Seek(0, SEEK_END), cnc_ccfile_td_seek(rust, 0, SEEK_END),
	          "resident seek end");
	check_int((int)cpp.Seek(100, SEEK_SET), cnc_ccfile_td_seek(rust, 100, SEEK_SET),
	          "resident seek clamp");
	check_state(cpp, rust, "resident after seek");

	cpp.Close();
	cnc_ccfile_td_close(rust);
	check_state(cpp, rust, "resident closed");
	cnc_ccfile_td_destroy(rust);
}

void drive_disk_mix(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string archive = dir + "/ARCHIVE.MIX";
	write_file(archive, "HDR!PAYLOAD!", 12);
	std::string requested = std::string("MIXDISK!") + archive;

	CCFileClass cpp(requested.c_str());
	void *rust = cnc_ccfile_td_create_named(requested.c_str());

	check_int(cpp.Is_Available(0), cnc_ccfile_td_is_available(rust, 0),
	          "diskmix available");
	check_int(cpp.Open(READ), cnc_ccfile_td_open(rust, READ), "diskmix open");
	check_int(cpp.Is_Open(), cnc_ccfile_td_is_open(rust), "diskmix is open");
	check_int((int)cpp.Size(), cnc_ccfile_td_size(rust), "diskmix size");
	check_state(cpp, rust, "diskmix state");

	int cpp_start = 0, cpp_len = 0, rust_start = 0, rust_len = 0;
	cnc_ccfile_td_bias(rust, &rust_start, &rust_len);
	cpp_start = cpp.BiasStart;
	cpp_len = cpp.BiasLength;
	check_int(cpp_start, rust_start, "diskmix bias start");
	check_int(cpp_len, rust_len, "diskmix bias length");

	std::vector<uint8_t> cpp_bytes(8), rust_bytes;
	int cpp_n = cpp.Read(cpp_bytes.data(), 8);
	int rust_n = read_bytes(rust, rust_bytes, 8);
	check_int(cpp_n, rust_n, "diskmix read n");
	check(cpp_bytes == rust_bytes, "diskmix read bytes");
	check_state(cpp, rust, "diskmix after read");

	char cpp_name[512], rust_name[512];
	std::snprintf(cpp_name, sizeof(cpp_name), "%s", cpp.File_Name());
	int got = cnc_ccfile_td_file_name(rust, rust_name, sizeof(rust_name));
	check(got > 0, "diskmix rust name");
	check(std::strcmp(cpp_name, rust_name) == 0, "diskmix name restored");
	cnc_ccfile_td_destroy(rust);
}

void drive_unknown(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string missing = dir + "/nothere.bin";
	CCFileClass cpp(missing.c_str());
	void *rust = cnc_ccfile_td_create_named(missing.c_str());

	check_int(cpp.Is_Available(0), cnc_ccfile_td_is_available(rust, 0),
	          "unknown available");
	check_int((int)cpp.Size(), cnc_ccfile_td_size(rust), "unknown size");
	check_int(cpp.Open(READ), cnc_ccfile_td_open(rust, READ), "unknown open");
	check_state(cpp, rust, "unknown state");
	cnc_ccfile_td_destroy(rust);
}

void drive_shim(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string file = dir + "/compat.bin";
	write_file(file, "01234567", 8);

	check_int(Find_File(file.c_str()), cnc_ccfile_td_find_file(file.c_str()),
	          "Find_File");
	int cpp_h = Open_File(file.c_str(), READ);
	int rust_h = cnc_ccfile_td_open_file(file.c_str(), READ);
	check_int(cpp_h, rust_h, "Open_File index");
	check_int((int)File_Size(cpp_h), (int)cnc_ccfile_td_file_size(rust_h),
	          "File_Size");
	std::vector<uint8_t> cpp_buf(4), rust_buf(4);
	int cpp_n = (int)Read_File(cpp_h, cpp_buf.data(), 4);
	int rust_n = cnc_ccfile_td_read_file(rust_h, rust_buf.data(), 4);
	check_int(cpp_n, rust_n, "Read_File n");
	check(cpp_buf == rust_buf, "Read_File bytes");
	check_int((int)Seek_File(cpp_h, 4, SEEK_SET),
	          (int)cnc_ccfile_td_seek_file(rust_h, 4, SEEK_SET), "Seek_File");
	Close_File(cpp_h);
	cnc_ccfile_td_close_file(rust_h);
	check_int((int)File_Size(cpp_h), (int)cnc_ccfile_td_file_size(rust_h),
	          "closed slot");

	WWDOS_Shutdown();
	cnc_ccfile_td_wwdos_shutdown();
	check_int(Find_File(file.c_str()), cnc_ccfile_td_find_file(file.c_str()),
	          "after WWDOS_Shutdown");
}

} // namespace

int main() {
	drive_plain("plain");
	drive_resident();
	drive_disk_mix("diskmix");
	drive_unknown("unknown");
	drive_shim("shim");

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("%d checks, %d failures\n", checks, failures);
	return 1;
}
