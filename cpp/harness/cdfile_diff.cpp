// Differential test: CDFileClass from REDALERT/CDFILE.CPP vs the cpp2rust
// translation (`cnc_cdfile`).
//
// The unit is the multiple-directory search layer over `BufferIOFileClass`:
// the static path chain, the `?:` CD substitution (whose probe is the
// `cnc_cdfile_get_cd_index` stub ABI both halves link), and the two `Open`
// forms. Both halves are driven through the same sequence and every return
// value, resolved name and static path is compared:
//
//   * `Set_Search_Drives` normalises each entry's trailing separator, splits on
//     `;`, skips a `?:` entry when no CD drive is selected, substitutes the CD
//     letter when a disc is reported, and keeps the raw list in `RawPath`;
//   * `Set_CD_Drive` shifts the current drive into the last slot;
//   * `Set_Name` resolves a bare name through the added search path, and leaves
//     it alone when `Searching(false)` disabled the search;
//   * `Open(name, READ)` searches, `Open(name, WRITE)` does not, and
//     `Open(rights)` is the base's plain open;
//   * `Clear_Search_Drives` and `Refresh_Search_Drives` rebuild the chain;
//   * `Reset_Raw_Path` empties only the saved list;
//   * `Get_Search_Path` is bounded.
//
// Both halves compile the same extraction, `cpp/extracted/cdfile`, whose
// `cdfilestub.h` spells `BufferIOFileClass` over stdio, non-virtual and
// inline. The CD probe is the crate's `#[no_mangle]` symbol, so the C++ side
// reads the same scripted answer the Rust side does; the harness resets and
// re-arms it for each half.
//
// Build/run manually:
//
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/cdfile -Icpp/win32shim \
//     cpp/harness/cdfile_diff.cpp cpp/extracted/cdfile/cdfile.cpp \
//     rust/target/release/libcnc_cdfile.a \
//     -lpthread -ldl -lm -o /tmp/cnc_cdfile_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>
#include <unistd.h>

#define private public
#define protected public
#include "cdfile.h"
#undef private
#undef protected

extern int Is_Disk_Inserted(int disk);

extern "C" {
void *cnc_cdfile_create();
void *cnc_cdfile_create_named(char const *filename);
void cnc_cdfile_destroy(void *handle);
int cnc_cdfile_file_name(void const *handle, char *out, int capacity);
int cnc_cdfile_is_available(void *handle, int forced);
int cnc_cdfile_is_open(void const *handle);
int cnc_cdfile_open(void *handle, int rights);
int cnc_cdfile_open_named(void *handle, char const *filename, int rights);
int cnc_cdfile_set_name(void *handle, char const *filename, char *out,
                        int capacity);
void cnc_cdfile_close(void *handle);
void cnc_cdfile_searching(void *handle, int on);
int cnc_cdfile_is_searching(void const *handle);
int cnc_cdfile_is_disk_inserted(int disk);
int cnc_cdfile_set_search_drives(char const *pathlist);
void cnc_cdfile_add_search_drive(char const *path);
void cnc_cdfile_clear_search_drives();
void cnc_cdfile_refresh_search_drives();
void cnc_cdfile_set_cd_drive(int drive);
int cnc_cdfile_get_cd_drive();
int cnc_cdfile_get_last_cd_drive();
int cnc_cdfile_is_there_search_drives();
int cnc_cdfile_get_search_path(int index, char *out, int capacity);
void cnc_cdfile_reset_raw_path();
int cnc_cdfile_raw_path(char *out, int capacity);
void cnc_cdfile_reset_state();
void cnc_cdfile_set_cd_index_result(int value);
int cnc_cdfile_cd_index_calls();
int cnc_cdfile_cd_index_drive();
int cnc_cdfile_cd_index_timeout();
void cnc_cdfile_reset_cd_index();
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
	if (c != rust) {
		std::printf("FAIL %s: cpp='%s' rust='%s'\n", what, c.c_str(),
		            rust.c_str());
		failures++;
	}
}

std::string temp_dir(char const *tag) {
	char buf[512];
	std::snprintf(buf, sizeof(buf), "/tmp/cnc_cdfile_diff_%s_%d", tag,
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
	int got = cnc_cdfile_get_search_path(index, buf, sizeof(buf));
	return got > 0 ? std::string(buf) : std::string();
}

std::string rust_raw_path() {
	char buf[512];
	int got = cnc_cdfile_raw_path(buf, sizeof(buf));
	return got > 0 ? std::string(buf) : std::string();
}

std::string rust_file_name(void *handle) {
	char buf[512];
	int got = cnc_cdfile_file_name(handle, buf, sizeof(buf));
	return got > 0 ? std::string(buf) : std::string();
}

void reset_cpp() {
	CDFileClass::Clear_Search_Drives();
	CDFileClass::CurrentCDDrive = 0;
	CDFileClass::LastCDDrive = 0;
	CDFileClass::RawPath[0] = 0;
	cnc_cdfile_reset_state();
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
	void *rust = cnc_cdfile_create_named(b.c_str());

	check_int(Is_Disk_Inserted(0), cnc_cdfile_is_disk_inserted(0),
	          "disk inserted");
	check_int(cpp.Is_Available(0), cnc_cdfile_is_available(rust, 0),
	          "plain available");
	check_int(cpp.Open(READ), cnc_cdfile_open(rust, READ), "plain open");
	check_int(cpp.Is_Open(), cnc_cdfile_is_open(rust), "plain is open");
	cpp.Close();
	cnc_cdfile_close(rust);
	check_int(cpp.Is_Open(), cnc_cdfile_is_open(rust), "plain closed");

	{
		char name[512];
		int got = cnc_cdfile_file_name(rust, name, sizeof(name));
		check(got > 0, "plain rust name present");
		check_str(b.c_str(), std::string(name), "plain rust name");
	}
	cnc_cdfile_destroy(rust);
}

void drive_parse() {
	reset_cpp();
	char list_a[] = "DATA;TWO\\";
	check_int(CDFileClass::Set_Search_Drives(list_a),
	          cnc_cdfile_set_search_drives("DATA;TWO\\"), "parse return");
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_is_there_search_drives(), "parse has drives");
	check_paths(2, "parse path");
	check_str(CDFileClass::RawPath, rust_raw_path(), "parse raw path");

	reset_cpp();
	char list_b[] = "?:\\DATA";
	check_int(CDFileClass::Set_Search_Drives(list_b),
	          cnc_cdfile_set_search_drives("?:\\DATA"), "question return");
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_is_there_search_drives(), "question has drives");
	check_paths(0, "question path");

	reset_cpp();
	char list_c[] = "DATA";
	check_int(CDFileClass::Set_Search_Drives(list_c),
	          cnc_cdfile_set_search_drives("DATA"), "trailing return");
	check_paths(1, "trailing path");

	reset_cpp();
	check_int(CDFileClass::Set_Search_Drives((char *)0),
	          cnc_cdfile_set_search_drives((char const *)0), "null list");
}

// The `?:` substitution is the one place the unit leaves itself: the probe's
// answer is the harness's input, so each half is run with the probe re-armed
// and the recorded arguments compared.
void drive_cd_probe() {
	// No CD selected: the entry is skipped, the probe is never called.
	reset_cpp();
	cnc_cdfile_reset_cd_index();
	char list_a[] = "?:\\DATA";
	int cpp_ret = CDFileClass::Set_Search_Drives(list_a);
	int cpp_calls = cnc_cdfile_cd_index_calls();
	std::string cpp_path = CDFileClass::Get_Search_Path(0)
	                           ? CDFileClass::Get_Search_Path(0) : "";

	cnc_cdfile_reset_state();
	cnc_cdfile_reset_cd_index();
	int rust_ret = cnc_cdfile_set_search_drives("?:\\DATA");
	int rust_calls = cnc_cdfile_cd_index_calls();
	std::string rust_path = rust_search_path(0);
	check_int(cpp_ret, rust_ret, "probe absent return");
	check_int(cpp_calls, rust_calls, "probe absent calls");
	check_str(cpp_path.c_str(), rust_path, "probe absent path");

	// CD selected and a disc reported: the drive letter is substituted.
	reset_cpp();
	cnc_cdfile_reset_cd_index();
	cnc_cdfile_set_cd_index_result(0);
	CDFileClass::Set_CD_Drive(3);
	cnc_cdfile_set_cd_drive(3);
	char list_b[] = "?:\\DATA";
	cpp_ret = CDFileClass::Set_Search_Drives(list_b);
	cpp_calls = cnc_cdfile_cd_index_calls();
	int cpp_drive = cnc_cdfile_cd_index_drive();
	int cpp_timeout = cnc_cdfile_cd_index_timeout();
	cpp_path = CDFileClass::Get_Search_Path(0)
	               ? CDFileClass::Get_Search_Path(0) : "";

	cnc_cdfile_reset_state();
	cnc_cdfile_reset_cd_index();
	cnc_cdfile_set_cd_index_result(0);
	cnc_cdfile_set_cd_drive(3);
	rust_ret = cnc_cdfile_set_search_drives("?:\\DATA");
	rust_calls = cnc_cdfile_cd_index_calls();
	int rust_drive = cnc_cdfile_cd_index_drive();
	int rust_timeout = cnc_cdfile_cd_index_timeout();
	rust_path = rust_search_path(0);
	check_int(cpp_ret, rust_ret, "probe found return");
	check_int(cpp_calls, rust_calls, "probe found calls");
	check_int(cpp_drive, rust_drive, "probe found drive");
	check_int(cpp_timeout, rust_timeout, "probe found timeout");
	check_str(cpp_path.c_str(), rust_path, "probe found path");
	check_str("D:\\DATA\\", rust_path, "probe found letter");

	// CD selected, no disc: found, but nothing added.
	reset_cpp();
	cnc_cdfile_reset_cd_index();
	cnc_cdfile_set_cd_index_result(-1);
	CDFileClass::Set_CD_Drive(5);
	cnc_cdfile_set_cd_drive(5);
	char list_c[] = "?:\\DATA";
	cpp_ret = CDFileClass::Set_Search_Drives(list_c);
	cpp_calls = cnc_cdfile_cd_index_calls();
	int cpp_has = CDFileClass::Is_There_Search_Drives();

	cnc_cdfile_reset_state();
	cnc_cdfile_reset_cd_index();
	cnc_cdfile_set_cd_index_result(-1);
	cnc_cdfile_set_cd_drive(5);
	rust_ret = cnc_cdfile_set_search_drives("?:\\DATA");
	rust_calls = cnc_cdfile_cd_index_calls();
	int rust_has = cnc_cdfile_is_there_search_drives();
	check_int(cpp_ret, rust_ret, "probe miss return");
	check_int(cpp_calls, rust_calls, "probe miss calls");
	check_int(cpp_has, rust_has, "probe miss has drives");
}

void drive_cd_slots() {
	reset_cpp();
	CDFileClass::Set_CD_Drive(3);
	cnc_cdfile_set_cd_drive(3);
	check_int(CDFileClass::Get_CD_Drive(), cnc_cdfile_get_cd_drive(),
	          "cd current 3");
	check_int(CDFileClass::Get_Last_CD_Drive(),
	          cnc_cdfile_get_last_cd_drive(), "cd last 0");
	CDFileClass::Set_CD_Drive(7);
	cnc_cdfile_set_cd_drive(7);
	check_int(CDFileClass::Get_CD_Drive(), cnc_cdfile_get_cd_drive(),
	          "cd current 7");
	check_int(CDFileClass::Get_Last_CD_Drive(),
	          cnc_cdfile_get_last_cd_drive(), "cd last 3");
}

void drive_search(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string prefix = dir + "/";
	write_file(dir + "/found_cpp.bin", "x", 1);
	write_file(dir + "/found_rust.bin", "x", 1);

	reset_cpp();
	CDFileClass::Add_Search_Drive((char *)prefix.c_str());
	cnc_cdfile_add_search_drive(prefix.c_str());
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_is_there_search_drives(), "search has drives");
	check_paths(0, "search path");

	CDFileClass cpp("found_cpp.bin");
	void *rust = cnc_cdfile_create_named("found_rust.bin");
	check_int(cpp.Is_Available(0), cnc_cdfile_is_available(rust, 0),
	          "search available");
	check_str((std::string(dir) + "/found_cpp.bin").c_str(),
	          std::string(cpp.File_Name()), "search cpp name");
	check_str((std::string(dir) + "/found_rust.bin").c_str(),
	          rust_file_name(rust), "search rust name");
	cnc_cdfile_destroy(rust);

	reset_cpp();
	CDFileClass::Add_Search_Drive((char *)prefix.c_str());
	cnc_cdfile_add_search_drive(prefix.c_str());
	CDFileClass disabled("found_cpp.bin");
	disabled.Searching(0);
	void *rust_disabled = cnc_cdfile_create_named("found_rust.bin");
	cnc_cdfile_searching(rust_disabled, 0);
	check_int((int)(disabled.IsDisabled == 0),
	          cnc_cdfile_is_searching(rust_disabled), "disabled flag");
	check_int(disabled.Is_Available(0),
	          cnc_cdfile_is_available(rust_disabled, 0), "disabled available");
	check_int((int)disabled.Open(READ),
	          cnc_cdfile_open(rust_disabled, READ), "disabled open");
	// The name was resolved by the constructor while the search was still
	// enabled; `Searching(0)` only affects later lookups.
	check_str((std::string(dir) + "/found_cpp.bin").c_str(),
	          std::string(disabled.File_Name()), "disabled cpp name");
	check_str((std::string(dir) + "/found_rust.bin").c_str(),
	          rust_file_name(rust_disabled), "disabled rust name");
	cnc_cdfile_destroy(rust_disabled);

	// An unfound name falls back to the plain spelling.
	reset_cpp();
	CDFileClass::Add_Search_Drive((char *)prefix.c_str());
	cnc_cdfile_add_search_drive(prefix.c_str());
	CDFileClass missing("absent_cpp.bin");
	void *rust_missing = cnc_cdfile_create_named("absent_rust.bin");
	check_str("absent_cpp.bin", std::string(missing.File_Name()),
	          "missing cpp name");
	check_str("absent_rust.bin", rust_file_name(rust_missing),
	          "missing rust name");
	check_int(missing.Is_Available(0),
	          cnc_cdfile_is_available(rust_missing, 0), "missing available");
	cnc_cdfile_destroy(rust_missing);
}

void drive_open_forms(char const *tag) {
	std::string dir = temp_dir(tag);
	std::string prefix = dir + "/";
	write_file(dir + "/data.bin", "abcdefgh", 8);

	// `Open(name, READ)` searches.
	reset_cpp();
	CDFileClass::Add_Search_Drive((char *)prefix.c_str());
	cnc_cdfile_add_search_drive(prefix.c_str());
	CDFileClass cpp;
	void *rust = cnc_cdfile_create();
	check_int(cpp.Open("data.bin", READ),
	          cnc_cdfile_open_named(rust, "data.bin", READ), "open read");
	check_int(cpp.Is_Open(), cnc_cdfile_is_open(rust), "open read state");
	check_str(cpp.File_Name(), rust_file_name(rust), "open read name");
	cpp.Close();
	cnc_cdfile_close(rust);
	cnc_cdfile_destroy(rust);

	// `Open(name, WRITE)` does not search.
	reset_cpp();
	CDFileClass::Add_Search_Drive((char *)prefix.c_str());
	cnc_cdfile_add_search_drive(prefix.c_str());
	std::string cpp_out = dir + "/write_cpp.bin";
	std::string rust_out = dir + "/write_rust.bin";
	CDFileClass cpp_w;
	void *rust_w = cnc_cdfile_create();
	check_int(cpp_w.Open(cpp_out.c_str(), WRITE),
	          cnc_cdfile_open_named(rust_w, rust_out.c_str(), WRITE),
	          "open write");
	check_str(cpp_out.c_str(), std::string(cpp_w.File_Name()),
	          "open write cpp name");
	check_str(rust_out.c_str(), rust_file_name(rust_w),
	          "open write rust name");
	cpp_w.Close();
	cnc_cdfile_close(rust_w);
	cnc_cdfile_destroy(rust_w);

	// `Open(rights)` is the plain open of the current name.
	reset_cpp();
	std::string plain = dir + "/data.bin";
	CDFileClass cpp_r(plain.c_str());
	void *rust_r = cnc_cdfile_create_named(plain.c_str());
	check_int(cpp_r.Open(READ), cnc_cdfile_open(rust_r, READ), "open plain");
	check_int(cpp_r.Is_Open(), cnc_cdfile_is_open(rust_r), "open plain state");
	cpp_r.Close();
	cnc_cdfile_close(rust_r);
	cnc_cdfile_destroy(rust_r);
}

void drive_refresh() {
	reset_cpp();
	char list_a[] = "R1;R2";
	CDFileClass::Set_Search_Drives(list_a);
	cnc_cdfile_set_search_drives("R1;R2");
	CDFileClass::Clear_Search_Drives();
	cnc_cdfile_clear_search_drives();
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_is_there_search_drives(), "cleared drives");
	CDFileClass::Refresh_Search_Drives();
	cnc_cdfile_refresh_search_drives();
	check_paths(2, "refresh path");
	check_str(CDFileClass::RawPath, rust_raw_path(), "refresh raw path");
}

void drive_raw_path() {
	reset_cpp();
	char list_a[] = "KEEP";
	CDFileClass::Set_Search_Drives(list_a);
	cnc_cdfile_set_search_drives("KEEP");
	check_str(CDFileClass::RawPath, rust_raw_path(), "raw path before reset");
	CDFileClass::Reset_Raw_Path();
	cnc_cdfile_reset_raw_path();
	check_str(CDFileClass::RawPath, rust_raw_path(), "raw path reset");
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_is_there_search_drives(), "raw path keeps drives");
}

void drive_named_constructor() {
	reset_cpp();
	CDFileClass::Add_Search_Drive((char *)"KEEP/");
	cnc_cdfile_add_search_drive("KEEP/");
	char list_a[] = "RAW";
	CDFileClass::Set_Search_Drives(list_a);
	cnc_cdfile_set_search_drives("RAW");
	CDFileClass cpp("x");
	void *rust = cnc_cdfile_create_named("x");
	check_int(CDFileClass::Is_There_Search_Drives(),
	          cnc_cdfile_is_there_search_drives(), "ctor keeps chain");
	check_str(CDFileClass::RawPath, rust_raw_path(), "ctor keeps raw path");
	cnc_cdfile_destroy(rust);
}

} // namespace

int main() {
	drive_plain("plain");
	drive_parse();
	drive_cd_probe();
	drive_cd_slots();
	drive_search("search");
	drive_open_forms("openforms");
	drive_refresh();
	drive_raw_path();
	drive_named_constructor();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("%d checks, %d failures\n", checks, failures);
	return 1;
}
