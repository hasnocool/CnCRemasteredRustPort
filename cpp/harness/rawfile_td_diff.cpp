// Differential test: RawFileClass from TIBERIANDAWN/RAWFILE.CPP vs the cpp2rust
// translation.
//
// RawFileClass is the first class in the file chain that actually performs
// I/O, over the DOS file API. The extraction spells that API over stdio
// (cpp/extracted/rawfile_td/rawfilestub.h) and both halves compile the same
// stub, so what is compared is the module's own logic: the transient
// open/close of Read/Write on a closed file, the bias arithmetic, Size's
// side effect of setting BiasLength, Create/Delete, and the DOS date/time
// packing (both halves link the crate's cnc_dos_getftime/cnc_dos_setftime).
//
// Measured with tools/measure_units.py --defines shipped: 301 own live
// lines, reaching only RawFileClass. The class is de-virtualised in the
// extraction (tools/prepare_rawfile_td.py): wwfile.h's FileClass is a pure
// abstract base, and with it in place cpp2rust drops every method body.
//
// What is deliberately NOT driven, because the shipped code never returns:
// Open on a missing file for read (Error is a no-op here, so the retry loop
// spins forever), Open with an unrecognised rights value, and Seek on a
// closed file (raw seek on a null handle). Is_Available is the probe that
// does return false for a missing file, and it is driven.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/rawfile_td -isystem cpp/win32shim \
//     cpp/harness/rawfile_td_diff.cpp cpp/extracted/rawfile_td/rawfile.cpp \
//     rust/target/release/libcnc_rawfile_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_rawfile_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>
#include <vector>
#include <sys/stat.h>
#include <sys/types.h>
#include <fcntl.h>
#include <unistd.h>
#include <dirent.h>

#include "rawfile.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_rawfile_td_create(void);
void *cnc_rawfile_td_create_named(char const *filename);
void cnc_rawfile_td_destroy(void *handle);
int cnc_rawfile_td_file_name(void const *handle, char *out, int capacity);
int cnc_rawfile_td_set_name(void *handle, char const *filename, char *out,
                         int capacity);
int cnc_rawfile_td_is_available(void *handle, int forced);
int cnc_rawfile_td_is_open(void const *handle);
int cnc_rawfile_td_open(void *handle, int rights);
int cnc_rawfile_td_open_named(void *handle, char const *filename, int rights);
int cnc_rawfile_td_create_file(void *handle);
int cnc_rawfile_td_delete(void *handle);
int cnc_rawfile_td_read(void *handle, void *out, int len);
int cnc_rawfile_td_write(void *handle, void const *src, int len);
int cnc_rawfile_td_seek(void *handle, int pos, int dir);
int cnc_rawfile_td_size(void *handle);
void cnc_rawfile_td_close(void *handle);
void cnc_rawfile_td_bias(void *handle, int start, int length);
uint32_t cnc_rawfile_td_get_date_time(void *handle);
int cnc_rawfile_td_set_date_time(void *handle, uint32_t datetime);
void cnc_rawfile_td_error(void *handle, int code);
int cnc_rawfile_td_rights(void const *handle);
int cnc_rawfile_td_bias_start(void const *handle);
int cnc_rawfile_td_bias_length(void const *handle);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what) {
	checks++;
	if (!ok) {
		std::printf("FAIL %s\n", what);
		failures++;
	}
}

std::string hex_bytes(unsigned char const *p, int n) {
	static char const *digits = "0123456789abcdef";
	std::string s;
	for (int i = 0; i < n; i++) {
		s += digits[p[i] >> 4];
		s += digits[p[i] & 15];
	}
	return s;
}

// One side of the comparison, behind a single interface. `dir` is the
// side's own scratch directory, so both sides work on identically seeded
// files under different paths; logs record basenames, never full paths.
struct Ops {
	virtual ~Ops() {}
	virtual void create_default() = 0;
	virtual void create_named(std::string const &path) = 0;
	virtual void destroy() = 0;
	virtual std::string file_name() = 0;
	virtual std::string set_name(char const *path) = 0; // null clears
	virtual int is_available(int forced) = 0;
	virtual int is_open() = 0;
	virtual int open(int rights) = 0;
	virtual int open_named(std::string const &path, int rights) = 0;
	virtual int create_file() = 0;
	virtual int delete_file() = 0;
	virtual int read(unsigned char *buf, int len) = 0;
	virtual int write(unsigned char const *buf, int len) = 0;
	virtual int seek(int pos, int dir) = 0;
	virtual int size() = 0;
	virtual void close() = 0;
	virtual void bias(int start, int length) = 0;
	virtual uint32_t get_date_time() = 0;
	virtual int set_date_time(uint32_t dt) = 0;
	virtual void error(int code) = 0;
	virtual int rights() = 0;
	virtual int bias_start() = 0;
	virtual int bias_length() = 0;
};

struct CppOps : Ops {
	RawFileClass *f;
	std::string dir;
	CppOps(std::string const &d) : f(NULL), dir(d) {}
	~CppOps() { destroy(); }
	std::string base(std::string const &p) {
		// Log the name relative to the scratch dir when it is under it.
		if (p.compare(0, dir.size(), dir) == 0) return p.substr(dir.size());
		return p;
	}
	void create_default() { f = new RawFileClass(); }
	void create_named(std::string const &path) { f = new RawFileClass(path.c_str()); }
	void destroy() { delete f; f = NULL; }
	std::string file_name() {
		char const *p = f->File_Name();
		return p ? base(p) : "<null>";
	}
	std::string set_name(char const *path) {
		char const *p = f->Set_Name(path);
		return p ? base(p) : "<null>";
	}
	int is_available(int forced) { return f->Is_Available(forced); }
	int is_open() { return f->Is_Open(); }
	int open(int rights) { return f->Open(rights); }
	int open_named(std::string const &path, int rights) {
		return f->Open(path.c_str(), rights);
	}
	int create_file() { return f->Create(); }
	int delete_file() { return f->Delete(); }
	int read(unsigned char *buf, int len) { return f->Read(buf, len); }
	int write(unsigned char const *buf, int len) { return f->Write(buf, len); }
	int seek(int pos, int dir) { return f->Seek(pos, dir); }
	int size() { return f->Size(); }
	void close() { f->Close(); }
	void bias(int start, int length) { f->Bias(start, length); }
	uint32_t get_date_time() { return f->Get_Date_Time(); }
	int set_date_time(uint32_t dt) { return f->Set_Date_Time(dt) ? 1 : 0; }
	void error(int code) { f->Error(code); }
	int rights() { return f->Rights; }
	int bias_start() { return f->BiasStart; }
	int bias_length() { return f->BiasLength; }
};

struct RustOps : Ops {
	void *h;
	RustOps(std::string const &) : h(NULL) {}
	~RustOps() { destroy(); }
	void create_default() { h = cnc_rawfile_td_create(); }
	void create_named(std::string const &path) {
		h = cnc_rawfile_td_create_named(path.c_str());
	}
	void destroy() { cnc_rawfile_td_destroy(h); h = NULL; }
	std::string file_name() {
		char buf[1024];
		int n = cnc_rawfile_td_file_name(h, buf, (int)sizeof(buf));
		if (n <= 1 || buf[0] == '\0') return "<null>";
		// Strip this side's scratch dir: the caller passes paths under it,
		// and the log compares basenames. The dir is recovered from the
		// last '/' on the Rust side by the scenario log helper instead;
		// here just return the raw string and let the log strip prefixes
		// common to both sides (see `shorten` in the scenario runner).
		return std::string(buf);
	}
	std::string set_name(char const *path) {
		char buf[1024];
		int n = cnc_rawfile_td_set_name(h, path, buf, (int)sizeof(buf));
		if (n <= 1 || buf[0] == '\0') return "<null>";
		return std::string(buf);
	}
	int is_available(int forced) { return cnc_rawfile_td_is_available(h, forced); }
	int is_open() { return cnc_rawfile_td_is_open(h); }
	int open(int rights) { return cnc_rawfile_td_open(h, rights); }
	int open_named(std::string const &path, int rights) {
		return cnc_rawfile_td_open_named(h, path.c_str(), rights);
	}
	int create_file() { return cnc_rawfile_td_create_file(h); }
	int delete_file() { return cnc_rawfile_td_delete(h); }
	int read(unsigned char *buf, int len) { return cnc_rawfile_td_read(h, buf, len); }
	int write(unsigned char const *buf, int len) {
		return cnc_rawfile_td_write(h, buf, len);
	}
	int seek(int pos, int dir) { return cnc_rawfile_td_seek(h, pos, dir); }
	int size() { return cnc_rawfile_td_size(h); }
	void close() { cnc_rawfile_td_close(h); }
	void bias(int start, int length) { cnc_rawfile_td_bias(h, start, length); }
	uint32_t get_date_time() { return cnc_rawfile_td_get_date_time(h); }
	int set_date_time(uint32_t dt) { return cnc_rawfile_td_set_date_time(h, dt); }
	void error(int code) { cnc_rawfile_td_error(h, code); }
	int rights() { return cnc_rawfile_td_rights(h); }
	int bias_start() { return cnc_rawfile_td_bias_start(h); }
	int bias_length() { return cnc_rawfile_td_bias_length(h); }
};

// Strip everything up to the last '/' so full paths log identically.
std::string shorten(std::string const &s) {
	std::string::size_type slash = s.rfind('/');
	if (slash == std::string::npos) return s;
	return s.substr(slash + 1);
}

struct Log {
	std::vector<std::string> lines;
	void add(std::string const &what, long long value) {
		char buf[128];
		std::snprintf(buf, sizeof(buf), "%s=%lld", what.c_str(), value);
		lines.push_back(buf);
	}
	void add_name(std::string const &what, std::string const &value) {
		lines.push_back(what + "=" + (value == "<null>" ? value : shorten(value)));
	}
	void add_bytes(std::string const &what, unsigned char const *p, int n) {
		lines.push_back(what + "=" + hex_bytes(p, n));
	}
};

void snapshot(Ops &o, Log &log, char const *tag) {
	std::string t(tag);
	log.add(t + ".is_open", o.is_open());
	log.add(t + ".rights", o.rights());
	log.add(t + ".bias_start", o.bias_start());
	log.add(t + ".bias_length", o.bias_length());
}

void do_read(Ops &o, Log &log, char const *tag, int len) {
	std::vector<unsigned char> buf(len > 0 ? len : 1, 0xEE);
	int n = o.read(buf.data(), len);
	log.add(std::string(tag) + ".n", n);
	log.add_bytes(std::string(tag) + ".bytes", buf.data(),
	              n > 0 ? n : 0);
}

void do_write(Ops &o, Log &log, char const *tag, char const *data) {
	int len = (int)std::strlen(data);
	int n = o.write((unsigned char const *)data, len);
	log.add(std::string(tag) + ".n", n);
}

// Packed DOS date/time words: 2024-02-29 13:14:16 and 2030-12-31 23:59:58.
uint32_t const DT1 = ((44u << 9) | (2u << 5) | 29u) << 16
	| ((13u << 11) | (14u << 5) | 8u);
uint32_t const DT2 = ((50u << 9) | (12u << 5) | 31u) << 16
	| ((23u << 11) | (59u << 5) | 29u);

void scenarios(Ops &o, std::string const &dir, Log &log) {
	unsigned char buf[64];
	std::string seed = dir + "/seed100.bin";
	std::string seed20 = dir + "/seed20.bin";
	std::string missing = dir + "/missing.bin";
	std::string fresh = dir + "/fresh.bin";
	std::string biasf = dir + "/bias.bin";
	std::string datesf = dir + "/dates.bin";
	std::string emptyf = dir + "/empty.bin";
	std::string zerof = dir + "/zero.bin";
	std::string switcha = dir + "/switch_a.bin";
	std::string switchb = dir + "/switch_b.bin";

	// S1: default-constructed object, then named via Set_Name.
	o.create_default();
	o.error(42);
	log.add_name("s1.name0", o.file_name());
	snapshot(o, log, "s1.def");
	log.add("s1.avail", o.is_available(0));
	log.add_name("s1.setnull", o.set_name(NULL));
	log.add_name("s1.set", o.set_name(seed.c_str()));
	log.add_name("s1.name1", o.file_name());
	log.add("s1.avail2", o.is_available(0));
	o.destroy();

	// S2: named missing file -- the probe that returns false.
	o.create_named(missing);
	log.add_name("s2.name", o.file_name());
	snapshot(o, log, "s2.named");
	log.add("s2.avail", o.is_available(0));
	log.add("s2.delete", o.delete_file());
	log.add("s2.getdt", o.get_date_time());
	log.add("s2.setdt", o.set_date_time(DT1));
	o.destroy();

	// S3: open for read; Size sets BiasLength as a side effect.
	o.create_named(seed);
	log.add("s3.avail", o.is_available(0));
	log.add("s3.avail_forced", o.is_available(1));
	log.add("s3.open", o.open(READ));
	snapshot(o, log, "s3.opened");
	log.add("s3.size", o.size());
	log.add("s3.biaslen_after_size", o.bias_length());
	do_read(o, log, "s3.read10", 10);
	log.add("s3.seek0", o.seek(0, SEEK_SET));
	do_read(o, log, "s3.read5", 5);
	log.add("s3.seek_cur", o.seek(5, SEEK_CUR));
	do_read(o, log, "s3.read4", 4);
	log.add("s3.seek_end", o.seek(-2, SEEK_END));
	do_read(o, log, "s3.read_past_eof", 10);
	log.add("s3.seek_clamp", o.seek(1000, SEEK_SET));
	do_read(o, log, "s3.read_at_eof", 1);
	o.close();
	log.add("s3.is_open_after_close", o.is_open());
	o.destroy();

	// S4: transient read/write on a closed file; a transient write truncates.
	o.create_named(seed20);
	do_read(o, log, "s4.transient_read", 6);
	log.add("s4.is_open_after_read", o.is_open());
	do_write(o, log, "s4.transient_write", "XYZ");
	log.add("s4.is_open_after_write", o.is_open());
	log.add("s4.size", o.size()); // 3; sets BiasLength=3
	do_write(o, log, "s4.transient_write2", "MORE");
	log.add("s4.biaslen", o.bias_length()); // grows to 4
	log.add("s4.size2", o.size());
	o.destroy();

	// S5: Create truncates/creates, Delete removes.
	o.create_named(fresh);
	log.add("s5.create", o.create_file());
	log.add("s5.avail", o.is_available(0));
	log.add("s5.size_empty", o.size());
	log.add("s5.open_write", o.open(WRITE));
	do_write(o, log, "s5.write", "hello");
	o.close();
	log.add("s5.size5", o.size());
	log.add("s5.delete", o.delete_file());
	log.add("s5.avail_after_delete", o.is_available(0));
	log.add("s5.delete_again", o.delete_file());
	o.destroy();

	// S6: READ|WRITE on a missing file creates it (r+b, then w+b fallback).
	o.create_default();
	log.add("s6.open_named", o.open_named(fresh.c_str(), READ | WRITE));
	do_write(o, log, "s6.write", "0123456789");
	log.add("s6.seek0", o.seek(0, SEEK_SET));
	do_read(o, log, "s6.read", 10);
	log.add("s6.seek3", o.seek(3, SEEK_SET));
	do_write(o, log, "s6.overwrite", "XYZ");
	log.add("s6.seek_end", o.seek(0, SEEK_END));
	do_write(o, log, "s6.append", "!");
	o.close();
	o.destroy();

	// S7: bias window over an open file.
	o.create_named(biasf);
	log.add("s7.open", o.open(READ | WRITE));
	o.bias(10, 30);
	snapshot(o, log, "s7.biased");
	log.add("s7.size", o.size());
	log.add("s7.seek0", o.seek(0, SEEK_SET));
	do_read(o, log, "s7.read5", 5);
	log.add("s7.seek_clamp", o.seek(1000, SEEK_SET));
	do_read(o, log, "s7.read_at_biased_end", 1);
	log.add("s7.seek_cur_back", o.seek(-5, SEEK_CUR));
	do_write(o, log, "s7.write_qq", "QQ");
	log.add("s7.seek_end", o.seek(30, SEEK_SET));
	do_write(o, log, "s7.write_zzzzz", "ZZZZZ");
	log.add("s7.biaslen_grown", o.bias_length());
	log.add("s7.size_grown", o.size());
	o.bias(0, -1);
	log.add("s7.biaslen_reset", o.bias_length());
	log.add("s7.size_unbiased", o.size());
	o.close();
	o.destroy();

	// S8: DOS date/time. Open READ|WRITE: Set_Date_Time refuses (the shipped
	// Rights==READ check). Closed: it opens READ, stamps, closes.
	o.create_named(datesf);
	log.add("s8.open_rw", o.open(READ | WRITE));
	log.add("s8.setdt_rw_open", o.set_date_time(DT1));
	o.close();
	log.add("s8.setdt_closed", o.set_date_time(DT1));
	log.add("s8.getdt_closed", o.get_date_time());
	log.add("s8.open_read", o.open(READ));
	log.add("s8.getdt_open", o.get_date_time());
	log.add("s8.setdt_read_open", o.set_date_time(DT2));
	log.add("s8.getdt_after", o.get_date_time());
	o.close();
	log.add("s8.open_write", o.open(WRITE));
	log.add("s8.setdt_write_open", o.set_date_time(DT1));
	o.close();
	// No getdt_final readback here: the WRITE open above restamped the
	// mtime to "now" (2-second DOS granularity), which would compare two
	// different wall-clock words across the halves.
	o.destroy();

	// S9: Set_Name switching, including clearing the name.
	o.create_named(switcha);
	log.add_name("s9.set_b", o.set_name(switchb.c_str()));
	log.add_name("s9.name_b", o.file_name());
	log.add_name("s9.set_null", o.set_name(NULL));
	log.add_name("s9.name_null", o.file_name());
	log.add("s9.avail_noname", o.is_available(0));
	log.add_name("s9.set_a", o.set_name(switcha.c_str()));
	log.add("s9.open", o.open(READ));
	do_read(o, log, "s9.read3", 3);
	o.close();
	o.destroy();

	// S10: empty file.
	o.create_named(emptyf);
	log.add("s10.avail", o.is_available(0));
	log.add("s10.open", o.open(READ));
	log.add("s10.size", o.size());
	do_read(o, log, "s10.read", 5);
	log.add("s10.seek_end", o.seek(0, SEEK_END));
	o.close();
	o.destroy();

	// S11: zero-length transient write still truncates (opens WRITE).
	o.create_named(zerof);
	do_read(o, log, "s11.read0", 0);
	log.add("s11.is_open", o.is_open());
	log.add("s11.write0", o.write(buf, 0));
	log.add("s11.is_open2", o.is_open());
	log.add("s11.size", o.size());
	o.destroy();
}

bool write_file(std::string const &path, std::vector<unsigned char> const &data) {
	FILE *f = std::fopen(path.c_str(), "wb");
	if (!f) return false;
	if (!data.empty() && std::fwrite(data.data(), 1, data.size(), f) != data.size()) {
		std::fclose(f);
		return false;
	}
	return std::fclose(f) == 0;
}

std::vector<unsigned char> pattern(int n, int seed) {
	std::vector<unsigned char> v(n);
	for (int i = 0; i < n; i++) v[i] = (unsigned char)(i * 31 + seed);
	return v;
}

void stamp(std::string const &path) {
	struct timespec ts[2];
	ts[0].tv_sec = 1700000000;
	ts[0].tv_nsec = 0;
	ts[1] = ts[0];
	utimensat(AT_FDCWD, path.c_str(), ts, 0);
}

bool seed_dir(std::string const &dir) {
	if (mkdir(dir.c_str(), 0755) != 0) return false;
	bool ok = true;
	ok = ok && write_file(dir + "/seed100.bin", pattern(100, 7));
	ok = ok && write_file(dir + "/seed20.bin", pattern(20, 3));
	ok = ok && write_file(dir + "/bias.bin", pattern(100, 7));
	ok = ok && write_file(dir + "/dates.bin", pattern(16, 9));
	ok = ok && write_file(dir + "/empty.bin", std::vector<unsigned char>());
	ok = ok && write_file(dir + "/zero.bin", pattern(12, 5));
	ok = ok && write_file(dir + "/switch_a.bin", pattern(8, 11));
	ok = ok && write_file(dir + "/switch_b.bin", pattern(8, 13));
	// Identical mtimes, so Get_Date_Time reads the same word on both sides.
	stamp(dir + "/seed100.bin");
	stamp(dir + "/dates.bin");
	return ok;
}

std::vector<std::string> list_files(std::string const &dir) {
	std::vector<std::string> names;
	DIR *d = opendir(dir.c_str());
	if (!d) return names;
	while (struct dirent *e = readdir(d)) {
		if (e->d_name[0] != '.') names.push_back(e->d_name);
	}
	closedir(d);
	return names;
}

std::vector<unsigned char> read_file(std::string const &path, bool &ok) {
	FILE *f = std::fopen(path.c_str(), "rb");
	ok = f != NULL;
	std::vector<unsigned char> v;
	if (!f) return v;
	unsigned char chunk[256];
	size_t n;
	while ((n = std::fread(chunk, 1, sizeof(chunk), f)) > 0) {
		v.insert(v.end(), chunk, chunk + n);
	}
	std::fclose(f);
	return v;
}

void compare_dirs(std::string const &a, std::string const &b) {
	std::vector<std::string> an = list_files(a);
	std::vector<std::string> bn = list_files(b);
	for (size_t i = 0; i < an.size(); i++) {
		bool okb = false;
		std::vector<unsigned char> bv = read_file(b + "/" + an[i], okb);
		bool oka = false;
		std::vector<unsigned char> av = read_file(a + "/" + an[i], oka);
		check(okb, ("final file present on Rust side: " + an[i]).c_str());
		checks++;
		if (okb && av != bv) {
			std::printf("FAIL final bytes differ: %s (cpp %zu bytes, rust %zu)\n",
			            an[i].c_str(), av.size(), bv.size());
			failures++;
		}
	}
	for (size_t i = 0; i < bn.size(); i++) {
		bool oka = false;
		read_file(a + "/" + bn[i], oka);
		check(oka, ("final file present on C++ side: " + bn[i]).c_str());
	}
}

} // namespace

int main() {
	std::string cppdir = "/tmp/cnc_rawfile_td_diff_cpp";
	std::string rsdir = "/tmp/cnc_rawfile_td_diff_rs";
	std::string cmd = "rm -rf " + cppdir + " " + rsdir;
	if (std::system(cmd.c_str()) != 0) {
		std::printf("FAIL scratch setup\n");
		return 1;
	}
	if (!seed_dir(cppdir) || !seed_dir(rsdir)) {
		std::printf("FAIL seeding scratch dirs\n");
		return 1;
	}

	Log cpplog, rslog;
	{
		CppOps ops(cppdir);
		scenarios(ops, cppdir, cpplog);
	}
	{
		RustOps ops(rsdir);
		scenarios(ops, rsdir, rslog);
	}

	checks++;
	size_t common = cpplog.lines.size() < rslog.lines.size()
		? cpplog.lines.size() : rslog.lines.size();
	size_t diffs = 0;
	for (size_t i = 0; i < common; i++) {
		checks++;
		if (cpplog.lines[i] != rslog.lines[i]) {
			if (diffs < 20) {
				std::printf("FAIL log[%zu]: cpp %s | rust %s\n", i,
				            cpplog.lines[i].c_str(), rslog.lines[i].c_str());
			}
			diffs++;
			failures++;
		}
	}
	if (cpplog.lines.size() != rslog.lines.size()) {
		std::printf("FAIL log length: cpp %zu rust %zu\n",
		            cpplog.lines.size(), rslog.lines.size());
		failures++;
	}

	compare_dirs(cppdir, rsdir);

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
