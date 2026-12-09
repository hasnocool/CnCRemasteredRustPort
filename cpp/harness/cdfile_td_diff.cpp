// Differential test: CDFileClass from TIBERIANDAWN/CDFILE.CPP vs the cpp2rust
// translation.
//
// The unit is the multiple-directory search layer: the static path chain, the
// `?:` CD substitution, and the two `Open` forms. Both halves are driven
// through the same sequence and every return value, resolved name and static
// path is compared:
//
//   * a plain file opens, reads, seeks and sizes through the raw base;
//   * `Set_Search_Drives` normalises each entry's trailing separator, splits on
//     `;`, skips a `?:` entry when no CD drive is selected, and keeps the raw
//     list in `RawPath`;
//   * `Set_CD_Drive` shifts the current drive into the last slot;
//   * `Set_Name` resolves a bare name through the added search path, and leaves
//     it alone when `Searching(false)` disabled the search;
//   * `Clear_Search_Drives` and `Refresh_Search_Drives` rebuild the chain;
//   * `Create`/`Delete` touch the real file system.
//
// Both halves compile the same extraction, `cpp/extracted/cdfile_td`, whose
// `cdfilestub.h` spells `RawFileClass` over stdio.
//
// Build/run manually:
//
//   clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/cdfile_td -Icpp/win32shim \
//     cpp/harness/cdfile_td_diff.cpp cpp/extracted/cdfile_td/cdfile.cpp \
//     cpp/extracted/cdfile_td/cdfilestub.cpp \
//     rust/target/release/libcnc_cdfile_td.a \
//     -lpthread -ldl -lm -o /tmp/cnc_cdfile_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>
#include <vector>
#include <unistd.h>

#define private public
#define protected public
#include "cdfile.h"
#undef private
#undef protected

extern int Is_Disk_Inserted(int disk);

extern "C" {
void *cnc_cdfile_td_create();
void *cnc_cdfile_td_create_named(char const *filename);
void cnc_cdfile_td_destroy(void *handle);
int cnc_cdfile_td_file_name(void const *handle, char *out, int capacity);
int cnc_cdfile_td_is_available(void *handle, int forced);
int cnc_cdfile_td_is_open(void const *handle);
int cnc_cdfile_td_open(void *handle, int rights);
int cnc_cdfile_td_open_named(void *handle, char const *filename, int rights);
int cnc_cdfile_td_set_name(void *handle, char const *filename, char *out, int capacity);
int cnc_cdfile_td_create_file(void *handle);
int cnc_cdfile_td_delete(void *handle);
int cnc_cdfile_td_read(void *handle, void *out, int len);
int cnc_cdfile_td_write(void *handle, void const *src, int len);
int cnc_cdfile_td_seek(void *handle, int pos, int dir);
int cnc_cdfile_td_size(void *handle);
void cnc_cdfile_td_close(void *handle);
void cnc_cdfile_td_searching(void *handle, int on);
int cnc_cdfile_td_is_disk_inserted(int disk);
int cnc_cdfile_td_set_search_drives(char const *pathlist);
void cnc_cdfile_td_add_search_drive(char const *path);
void cnc_cdfile_td_clear_search_drives();
void cnc_cdfile_td_refresh_search_drives();
void cnc_cdfile_td_set_cd_drive(int drive);
int cnc_cdfile_td_get_cd_drive();
int cnc_cdfile_td_get_last_cd_drive();
int cnc_cdfile_td_is_there_search_drives();
int cnc_cdfile_td_get_search_path(int index, char *out, int capacity);
int cnc_cdfile_td_raw_path(char *out, int capacity);
void cnc_cdfile_td_reset_state();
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

void check_str(char const *cpp, std::string const &rust, char const *what) {
	checks++;
	std::string c = cpp ? cpp : "";
	std::string r = rust;
	if (c != r) {
		std::printf("FAIL %s: cpp='%s' rust='%s'\n", what, c.c_str(),
		            r.c_str());
		failures++;
	}
}

std::string temp_dir(char const *tag) {
	char buf[512];
	std::snprintf(buf, sizeof(buf), "/tmp/cnc_cdfile_td_diff_%s_%d", tag,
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

std::string rust_search_path(int index) {
	char buf[512];
	int got = cnc_cdfile_td_get_search_path(index, buf, sizeof(buf));
	return got > 0 ? std::string(buf) : std::string();
}

std::string rust_raw_path() {
	char buf[512];
	int got = cnc_cdfile_td_raw_path(buf, sizeof(buf));
	return got > 0 ? std::string(buf) : std::string();
}

void reset_cpp() {
	CDFileClass::Clear_Search_Drives();
	CDFileClass::CurrentCDDrive = 0;
	CDFileClass::LastCDDrive = 0;
	CDFileClass::RawPath[0] = 0;
	cnc_cdfile_td_reset_state();
}

void check_paths(int count, char const *what) {
	for (int i = 0; i < count; i++) {
		check_str(CDFileClass::Get_Search_Path(i), rust_search_path(i), what);
	}
	check_str(CDFileClass::Get_Search_Path(count), rust_search_path(count), what);
}

void drive_plain(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string a = dir + "/a_cpp.bin";
	std::string b = dir + "/a_rust.bin";
	write_file(a, "abcdefgh", 8);
	write_file(b, "abcdefgh", 8);

	CDFileClass cpp(a.c_str());
	void *rust = cnc_cdfile_td_create_named(b.c_str());

	check_int(Is_Disk_Inserted(0), cnc_cdfile_td_is_disk_inserted(0),
	          "disk inserted");
	check_int(cpp.Is_Available(0), cnc_cdfile_td_is_available(rust, 0),
	          "plain available");
	check_int(cpp.Open(READ), cnc_cdfile_td_open(rust, READ), "plain open");
	check_int(cpp.Is_Open(), cnc_cdfile_td_is_open(rust), "plain is open");
	check_int((int)cpp.Size(), cnc_cdfile_td_size(rust), "plain size");

	std::vector<uint8_t> cpp_bytes(8), rust_bytes(8);
	int cpp_n = (int)cpp.Read(cpp_bytes.data(), 8);
	int rust_n = cnc_cdfile_td_read(rust, rust_bytes.data(), 8);
	check_int(cpp_n, rust_n, "plain read n");
	check(cpp_bytes == rust_bytes, "plain read bytes");
	check_int((int)cpp.Seek(2, SEEK_SET), cnc_cdfile_td_seek(rust, 2, SEEK_SET),
	          "plain seek");
	check_int((int)cpp.Seek(0, SEEK_END), cnc_cdfile_td_seek(rust, 0, SEEK_END),
	          "plain seek end");
	check_int((int)cpp.Seek(100, SEEK_SET), cnc_cdfile_td_seek(rust, 100, SEEK_SET),
	          "plain seek clamp");

	cpp.Close();
	cnc_cdfile_td_close(rust);
	check_int(cpp.Is_Open(), cnc_cdfile_td_is_open(rust), "plain closed");
	cnc_cdfile_td_destroy(rust);
}

void drive_parse() {
	reset_cpp();
	char list_a[] = "DATA;TWO\\";
	check_int(CDFileClass::Set_Search_Drives(list_a),
	          cnc_cdfile_td_set_search_drives("DATA;TWO\\"), "parse return");
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_td_is_there_search_drives(), "parse has drives");
	check_paths(2, "parse path");
	check_str(CDFileClass::RawPath, rust_raw_path(), "parse raw path");

	reset_cpp();
	char list_b[] = "?:\\DATA";
	check_int(CDFileClass::Set_Search_Drives(list_b),
	          cnc_cdfile_td_set_search_drives("?:\\DATA"), "question return");
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_td_is_there_search_drives(), "question has drives");
	check_paths(0, "question path");

	reset_cpp();
	char list_c[] = "DATA";
	check_int(CDFileClass::Set_Search_Drives(list_c),
	          cnc_cdfile_td_set_search_drives("DATA"), "trailing return");
	check_paths(1, "trailing path");

	reset_cpp();
	check_int(CDFileClass::Set_Search_Drives((char *)0),
	          cnc_cdfile_td_set_search_drives((char const *)0), "null list");
}

void drive_cd_slots() {
	reset_cpp();
	CDFileClass::Set_CD_Drive(3);
	cnc_cdfile_td_set_cd_drive(3);
	check_int(CDFileClass::Get_CD_Drive(), cnc_cdfile_td_get_cd_drive(),
	          "cd current 3");
	check_int(CDFileClass::Get_Last_CD_Drive(),
	          cnc_cdfile_td_get_last_cd_drive(), "cd last 0");
	CDFileClass::Set_CD_Drive(7);
	cnc_cdfile_td_set_cd_drive(7);
	check_int(CDFileClass::Get_CD_Drive(), cnc_cdfile_td_get_cd_drive(),
	          "cd current 7");
	check_int(CDFileClass::Get_Last_CD_Drive(),
	          cnc_cdfile_td_get_last_cd_drive(), "cd last 3");
}

void drive_search(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string prefix = dir + "/";
	write_file(dir + "/found_cpp.bin", "x", 1);
	write_file(dir + "/found_rust.bin", "x", 1);

	reset_cpp();
	CDFileClass::Add_Search_Drive((char *)prefix.c_str());
	cnc_cdfile_td_add_search_drive(prefix.c_str());
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_td_is_there_search_drives(), "search has drives");
	check_paths(0, "search path");

	CDFileClass cpp("found_cpp.bin");
	void *rust = cnc_cdfile_td_create_named("found_rust.bin");
	check_int(cpp.Is_Available(0), cnc_cdfile_td_is_available(rust, 0),
	          "search available");
	check_str(cpp.File_Name(), std::string(dir + "/found_cpp.bin"),
	          "search cpp name");
	{
		char name[512];
		int got = cnc_cdfile_td_file_name(rust, name, sizeof(name));
		check(got > 0, "search rust name present");
		check_str((std::string(dir) + "/found_rust.bin").c_str(),
		          std::string(name), "search rust name");
	}
	cnc_cdfile_td_destroy(rust);

	reset_cpp();
	CDFileClass::Add_Search_Drive((char *)prefix.c_str());
	cnc_cdfile_td_add_search_drive(prefix.c_str());
	CDFileClass disabled("found_cpp.bin");
	disabled.Searching(0);
	void *rust_disabled = cnc_cdfile_td_create_named("found_rust.bin");
	cnc_cdfile_td_searching(rust_disabled, 0);
	check_int(disabled.Is_Available(0),
	          cnc_cdfile_td_is_available(rust_disabled, 0),
	          "disabled available");
	check_int((int)disabled.Open(READ),
	          cnc_cdfile_td_open(rust_disabled, READ), "disabled open");
	cnc_cdfile_td_destroy(rust_disabled);
}

void drive_refresh() {
	reset_cpp();
	char list_a[] = "R1;R2";
	CDFileClass::Set_Search_Drives(list_a);
	cnc_cdfile_td_set_search_drives("R1;R2");
	CDFileClass::Clear_Search_Drives();
	cnc_cdfile_td_clear_search_drives();
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_td_is_there_search_drives(), "cleared drives");
	CDFileClass::Refresh_Search_Drives();
	cnc_cdfile_td_refresh_search_drives();
	check_paths(2, "refresh path");
}

void drive_create_delete(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string a = dir + "/made_cpp.bin";
	std::string b = dir + "/made_rust.bin";
	CDFileClass cpp(a.c_str());
	void *rust = cnc_cdfile_td_create_named(b.c_str());
	cpp.Searching(0);
	cnc_cdfile_td_searching(rust, 0);
	check_int(cpp.Create(), cnc_cdfile_td_create_file(rust), "create");
	check_int(cpp.Is_Available(0), cnc_cdfile_td_is_available(rust, 0),
	          "created available");
	check_int(cpp.Delete(), cnc_cdfile_td_delete(rust), "delete");
	check_int(cpp.Is_Available(0), cnc_cdfile_td_is_available(rust, 0),
	          "deleted unavailable");
	cnc_cdfile_td_destroy(rust);
}

void drive_named_clears_raw_path() {
	reset_cpp();
	CDFileClass::Add_Search_Drive((char *)"KEEP/");
	cnc_cdfile_td_add_search_drive("KEEP/");
	CDFileClass cpp("x");
	void *rust = cnc_cdfile_td_create_named("x");
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_td_is_there_search_drives(), "ctor keeps chain");
	check_str(CDFileClass::RawPath, rust_raw_path(), "ctor clears raw path");
	cnc_cdfile_td_destroy(rust);
}

} // namespace

int main() {
	drive_plain("plain");
	drive_parse();
	drive_cd_slots();
	drive_search("search");
	drive_refresh();
	drive_create_delete("createdelete");
	drive_named_clears_raw_path();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("%d checks, %d failures\n", checks, failures);
	return 1;
}
