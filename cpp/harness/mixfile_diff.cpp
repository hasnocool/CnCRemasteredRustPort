// Differential test: MixFileClass from REDALERT/MIXFILE.CPP vs the cpp2rust
// translation.
//
// `MixFileClass` is the MIX archive reader -- the module every other one reads
// its assets through, and the deepest closure translated so far (mixfile.cpp
// plus the whole stream layer and the pk machinery it decodes encrypted indexes
// with). So the checks cover the three things it actually does, and each one has
// a way of being silently wrong:
//
//   * the header parse -- the legacy `count; size;` format and the extended
//     `0; flags;` one, whose index the module reads through a *different straw
//     chain* per flag word;
//   * the index -- sorted by CRC, so `Offset` is a binary search over the block
//     table the constructor built, and the whole module is wrong if that table
//     is one word wide or the CRC is 64 bits;
//   * `Cache` -- which seeks past the index, pulls the data section through the
//     chain (and, when a digest is attached, through a SHA straw) and compares
//     the trailing digest.
//
// The archives are built here, byte for byte, in both formats, with known
// names -- so the expected index, the expected data and the expected digest are
// all known independently of either implementation. The real `SETUP.MIX` files
// from the install are then read through both sides and compared against
// `cnc_assets::ParseMix`'s independent parse of the very same bytes.
//
// The flags, the count, the sizes and the cached block are private in the
// shipped class, and they are exactly what the Rust side exposes, so this
// translation unit compiles the closure with the access specifier lifted: it
// changes neither the layout nor the mangling, and only this unit sees it.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <algorithm>
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <string>
#include <vector>

#define private public
#include "mixfile.h"
#include "buff.h"
#include "rndstraw.h"
#undef private

// `externs.h` declares this straw and the game's startup defines it; the
// closure never does, so the harness owns the one instance the encrypted-header
// path draws its key stream from.
RandomStraw CryptRandom;

#include "sha.h"
#include "mixsample.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_mixfile_open(char const *filename);
void cnc_mixfile_destroy(void *handle);
int cnc_mixfile_is_available(void const *handle);
int cnc_mixfile_count(void const *handle);
int cnc_mixfile_data_size(void const *handle);
int cnc_mixfile_data_start(void const *handle);
int cnc_mixfile_has_digest(void const *handle);
int cnc_mixfile_is_encrypted(void const *handle);
int cnc_mixfile_entries(void const *handle, int *out, int capacity);
int cnc_mixfile_cache(void *handle);
int cnc_mixfile_free(void *handle);
int cnc_mixfile_byte_at(void const *handle, int index);
int cnc_mixfile_offset(char const *filename, void *placement);
}

/// What the Rust side reports for one located embedded file.
typedef struct {
	int32_t offset;
	int32_t size;
} CncMixfilePlacement;

namespace {

int failures = 0;
int checks = 0;


void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

/// One embedded file: the name it is keyed by and the bytes it holds.
struct Entry {
	std::string name;
	std::vector<uint8_t> data;
};

/// `Calculate_CRC`, which `mixfilestub.h` defines over `CRCEngine` and the
/// module's `Offset` hashes every filename with.
extern "C" int32_t Calculate_CRC(void const *buffer, int32_t len);

int32_t crc_of(std::string const &name) {
	std::string upper(name);
	for (char & c : upper) c = (char)toupper((unsigned char)c);
	return Calculate_CRC(upper.data(), (int32_t)upper.size());
}

void put_short(std::vector<uint8_t> &out, int32_t value) {
	out.push_back((uint8_t)(value & 0xFF));
	out.push_back((uint8_t)((value >> 8) & 0xFF));
}

void put_long(std::vector<uint8_t> &out, int32_t value) {
	for (int i = 0; i < 4; i++) out.push_back((uint8_t)((value >> (8 * i)) & 0xFF));
}

/// A row of the index as the archive builder writes it.
struct Row {
	int32_t crc;
	int32_t offset;
	int32_t size;
};

/// The index an archive built from `files` carries: sorted by signed CRC, which
/// is the order the module's binary search assumes.
std::vector<Row> rows_for(std::vector<Entry> const &files) {
	std::vector<Row> rows;
	rows.reserve(files.size());
	int32_t running = 0;
	for (Entry const & f : files) {
		Row r;
		r.crc = crc_of(f.name);
		r.offset = running;
		r.size = (int32_t)f.data.size();
		running += (int32_t)f.data.size();
		rows.push_back(r);
	}
	std::sort(rows.begin(), rows.end(),
	          [](Row const &a, Row const &b) { return a.crc < b.crc; });
	return rows;
}

/// Build an archive in memory. `digest` picks the extended format with the
/// digest flag set and a trailing SHA-1 of the data section, which is the only
/// shape the module's digest path can read.
std::vector<uint8_t> build_mix(std::vector<Entry> const &files, bool digest) {
	std::vector<Row> rows = rows_for(files);
	int32_t total = 0;
	for (Row const & r : rows) total += r.size;

	std::vector<uint8_t> out;
	if (digest) {
		put_short(out, 0);
		put_short(out, 1 /* MixFileFlag_Digest */);
	}
	put_short(out, (int32_t)files.size());
	put_long(out, total);
	for (Row const & r : rows) {
		put_long(out, r.crc);
		put_long(out, r.offset);
		put_long(out, r.size);
	}
	size_t header = out.size();
	for (Entry const & f : files) out.insert(out.end(), f.data.begin(), f.data.end());
	if (digest) {
		SHAEngine sha;
		sha.Hash(out.data() + header, total);
		char digest_bytes[20];
		sha.Result(digest_bytes);
		out.insert(out.end(), digest_bytes, digest_bytes + 20);
	}
	return out;
}

/// Pseudo-random bytes, so no two embedded files look alike.
void fill(std::vector<uint8_t> &out, size_t size, uint32_t seed) {
	out.resize(size);
	for (size_t i = 0; i < size; i++) {
		seed = seed * 1103515245u + 12345u;
		out[i] = (uint8_t)(seed >> 16);
	}
}

void write_file(char const *path, std::vector<uint8_t> const &bytes) {
	FILE *f = std::fopen(path, "wb");
	if (!f) { std::printf("  (cannot write %s)\n", path); return; }
	std::fwrite(bytes.data(), 1, bytes.size(), f);
	std::fclose(f);
}

/// Both sides over one archive: header, index, cache, offset, free.
void compare_archive(char const *path, std::vector<Entry> const &files,
                     bool digest, std::vector<uint8_t> const &bytes, int &index) {
	std::printf("  == %s (%s, %d embedded files)\n", path,
	            digest ? "digest extended" : "legacy plain", (int)files.size());
	std::vector<Row> rows = rows_for(files);
	int32_t expect_count = (int32_t)rows.size();
	int32_t expect_data = 0;
	for (Row const & r : rows) expect_data += r.size;
	// The header is 6 bytes in the plain format and 4 + 6 in the digested one.
	int32_t expect_start = (digest ? 10 : 6) + expect_count * 12;

	// --- C++ side.
	MixFileClass cpp(path, nullptr);
	// --- Rust side.
	void *rust = cnc_mixfile_open(path);

	check(cpp.Filename != nullptr && std::strcmp(cpp.Filename, path) == 0,
	      "filename is remembered", index);
	check(cnc_mixfile_is_available(rust) != 0, "rust: file was available", index);
	index++;

	check(cpp.Count == expect_count, "count", index);
	check(cnc_mixfile_count(rust) == expect_count, "rust: count", index);
	check(cpp.DataSize == expect_data, "data size", index);
	check(cnc_mixfile_data_size(rust) == expect_data, "rust: data size", index);
	check(cpp.DataStart == expect_start, "data start", index);
	check(cnc_mixfile_data_start(rust) == expect_start, "rust: data start", index);
	index++;

	int cflag = ((cpp.Flags & 0x01) != 0) ? 1 : 0;
	int cenc = ((cpp.Flags & 0x02) != 0) ? 1 : 0;
	check(cflag == (digest ? 1 : 0), "digest flag", index);
	check(cnc_mixfile_has_digest(rust) == cflag, "rust: digest flag", index);
	check(cenc == 0, "encrypted flag", index);
	check(cnc_mixfile_is_encrypted(rust) == 0, "rust: encrypted flag", index);
	index++;

	// The whole index, entry for entry.
	std::vector<int32_t> got(std::max<int32_t>(1, cpp.Count) * 3 + 8, -1);
	int32_t cgot = cnc_mixfile_entries(rust, got.data(), cpp.Count);
	check(cgot == expect_count, "rust: index length", index);
	for (int32_t i = 0; i < expect_count && i < cpp.Count; i++) {
		int32_t c_crc = cpp.HeaderBuffer ? cpp.HeaderBuffer[i].CRC : -1;
		int32_t c_off = cpp.HeaderBuffer ? cpp.HeaderBuffer[i].Offset : -1;
		int32_t c_size = cpp.HeaderBuffer ? cpp.HeaderBuffer[i].Size : -1;
		check(c_crc == rows[i].crc && c_off == rows[i].offset &&
		      c_size == rows[i].size, "index entry", (int)(i * 3 + 0));
		int32_t r_crc = got[i * 3 + 0];
		int32_t r_off = got[i * 3 + 1];
		int32_t r_size = got[i * 3 + 2];
		check(r_crc == rows[i].crc && r_off == rows[i].offset &&
		      r_size == rows[i].size, "rust: index entry", (int)(i * 3 + 1));
		check(r_crc == c_crc && r_off == c_off && r_size == c_size,
		      "index agrees", (int)(i * 3 + 2));
	}
	index += expect_count;

	// `Cache`: the whole data section, verified against the digest when there
	// is one.
	bool cok = cpp.Cache((Buffer const *)nullptr);
	int rok = cnc_mixfile_cache(rust);
	check(cok, "cache succeeds", index);
	check(rok == 1, "rust: cache succeeds", index);
	index++;

	if (cok) {
		check(cpp.Data != nullptr, "cache allocated the block", index);
		check(((cpp.Flags & 0x04) != 0), "cache marked the block allocated", index);
		// The cached bytes are the archive's data section, and both sides read
		// them through their own path: the C++ side through the pointer its
		// `Retrieve` returns, the Rust side through its own byte accessor.
		bool bytes_ok = true;
		bool agrees = true;
		for (int32_t i = 0; i < expect_data; i += 997) {
			uint8_t expected = bytes[expect_start + i];
			if (((uint8_t const *)cpp.Data)[i] != expected) bytes_ok = false;
			if (cnc_mixfile_byte_at(rust, i) != expected) agrees = false;
		}
		check(bytes_ok, "cached data is the data section", index);
		check(agrees, "rust: cached data is the data section", index);
		index++;
	}

	// `Offset`: by name, on the module's registered list. Both sides.
	for (Entry const & f : files) {
		void *crealptr = nullptr;
		MixFileClass *cmix = nullptr;
		int32_t coff = -1, csize = -1;
		bool cfound = MixFileClass::Offset(f.name.c_str(), &crealptr, &cmix, &coff, &csize);
		CncMixfilePlacement place = {-1, -1};
		int rfound = cnc_mixfile_offset(f.name.c_str(), &place);
		int32_t expect_off = 0, expect_size = 0;
		for (Row const & r : rows) {
			if (r.crc == crc_of(f.name)) { expect_off = r.offset; expect_size = r.size; break; }
		}
		check(cfound, "offset finds the file", index);
		check(cfound && csize == expect_size, "offset size", index);
		check(rfound == 1 && place.size == expect_size, "rust: offset size", index);
		// With the block cached the module hands back a pointer into it, and
		// reports the offset relative to the data section.
		check(cfound && coff == expect_off, "offset", index);
		check(cfound && crealptr != nullptr, "retrieve pointer", index);
		check(rfound == 1 && place.offset == expect_off, "rust: offset", index);
		// The bytes behind the pointer are the file's own.
		if (cfound && crealptr != nullptr) {
			bool same = true;
			for (size_t i = 0; i < f.data.size(); i += 13) {
				if (((uint8_t const *)crealptr)[i] != f.data[i]) { same = false; break; }
			}
			check(same, "the located bytes are the file's", index);
		}
		index++;
	}

	// `Free` releases the block and leaves the index, then a re-cache works.
	check(cnc_mixfile_free(rust) == 1, "rust: free", index);
	cpp.Free();
	check(cpp.Data == nullptr, "free released the block", index);
	check(cnc_mixfile_data_size(rust) == expect_data, "rust: index survives free", index);
	check(cnc_mixfile_cache(rust) == 1, "rust: re-cache", index);
	index++;

	cnc_mixfile_destroy(rust);
}

/// A real archive from the install, checked against an independent parse of the
/// same bytes.
void compare_real_archive(char const *path, int &index) {
	std::vector<uint8_t> bytes;
	if (!cnc_assets::ReadFile(path, bytes)) {
		std::printf("  (skipped %s: not readable)\n", path);
		return;
	}
	if (!cnc_assets::IsPlainMix(bytes)) {
		std::printf("  (skipped %s: encrypted index)\n", path);
		return;
	}
	std::vector<cnc_assets::Entry> entries;
	if (!cnc_assets::ParseMix(bytes, entries) || entries.empty()) return;

	MixFileClass cpp(path, nullptr);
	void *rust = cnc_mixfile_open(path);
	if (cpp.Filename == nullptr || cnc_mixfile_is_available(rust) == 0) {
		std::printf("  (skipped %s: not opened)\n", path);
		cnc_mixfile_destroy(rust);
		return;
	}
	int32_t start = 6 + (int32_t)entries.size() * 12;

	check(cpp.Count == (int32_t)entries.size(), "real: count matches the file", index);
	check(cnc_mixfile_count(rust) == (int32_t)entries.size(), "rust: real count", index);
	check(cpp.DataSize == (int32_t)bytes.size() - start, "real: data size", index);
	check(cnc_mixfile_data_size(rust) == (int32_t)bytes.size() - start,
	      "rust: real data size", index);
	check(cpp.DataStart == start, "real: data start", index);
	index += 4;

	// The index, entry for entry, against the parse.
	std::vector<int32_t> got(entries.size() * 3 + 8, -1);
	int32_t cgot = cnc_mixfile_entries(rust, got.data(), (int32_t)entries.size());
	check(cgot == (int32_t)entries.size(), "real: index length", index);
	for (size_t i = 0; i < entries.size(); i++) {
		int32_t c_crc = cpp.HeaderBuffer ? cpp.HeaderBuffer[i].CRC : -1;
		int32_t c_off = cpp.HeaderBuffer ? cpp.HeaderBuffer[i].Offset : -1;
		int32_t c_size = cpp.HeaderBuffer ? cpp.HeaderBuffer[i].Size : -1;
		check(c_crc == (int32_t)entries[i].crc, "real: index crc", (int)i);
		// The module reports the offset relative to its own data start; the
		// parse reports it from the file start.
		check(c_off + start == (int32_t)entries[i].offset, "real: index offset", (int)i);
		check(c_size == (int32_t)entries[i].size, "real: index size", (int)i);
		check(got[i * 3 + 0] == c_crc && got[i * 3 + 1] == c_off &&
		      got[i * 3 + 2] == c_size, "rust: real index agrees", (int)i);
	}
	index += (int)entries.size();

	check(cpp.Cache((Buffer const *)nullptr), "real: cache", index);
	check(cnc_mixfile_cache(rust) == 1, "rust: real cache", index);
	index++;
	if (cpp.Data != nullptr) {
		bool agrees = true;
		int32_t size = cnc_mixfile_data_size(rust);
		for (int32_t i = 0; i < size; i += 4093) {
			if (cnc_mixfile_byte_at(rust, i) != ((uint8_t const *)cpp.Data)[i]) {
				agrees = false;
				break;
			}
		}
		check(agrees, "real: the cached bytes agree", index);
	}
	index++;

	cnc_mixfile_destroy(rust);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> plain and digested archives built here\n");
	{
		std::vector<Entry> files;
		for (int i = 0; i < 9; i++) {
			Entry e;
			char name[32];
			std::snprintf(name, sizeof(name), "FILE%03d.BIN", i);
			e.name = name;
			fill(e.data, 13 + i * 37, 0x1234u + i);
			files.push_back(e);
		}
			for (bool digest : {false, true}) {
			std::vector<uint8_t> bytes = build_mix(files, digest);
					std::string path = digest ? "/tmp/cnc_mixfile_digest.mix"
			                          : "/tmp/cnc_mixfile_plain.mix";
			write_file(path.c_str(), bytes);
			compare_archive(path.c_str(), files, digest, bytes, index);
		}
	}

	// An archive with a single entry, and one whose data section is empty --
	// both are shapes the reader has to survive without reading off the end.
	std::printf("==> edge-shaped archives\n");
	{
		std::vector<Entry> one;
		Entry only;
		only.name = "ONLY.TXT";
		only.data = {1, 2, 3, 4, 5};
		one.push_back(only);
		std::vector<uint8_t> bytes = build_mix(one, false);
		write_file("/tmp/cnc_mixfile_one.mix", bytes);
		compare_archive("/tmp/cnc_mixfile_one.mix", one, false, bytes, index);

		// A 6-byte archive with no entries is deliberately *not* built: the
		// module would read the extended header's `FileHeader` off the end of
		// the file, so the size it reports is whatever was on the stack -- the
		// original's behaviour there is undefined, not a shape either side
		// needs to agree on.
	}

	// A file that is not there, and a file that is not a MIX at all: the
	// constructor returns early, and both sides have to agree that they did.
	std::printf("==> files that are not archives\n");
	{
		MixFileClass missing("/tmp/cnc_mixfile_does_not_exist.mix", nullptr);
		void *rust = cnc_mixfile_open("/tmp/cnc_mixfile_does_not_exist.mix");
		check(missing.Count == 0, "missing file: no index", index);
		check(cnc_mixfile_count(rust) == 0, "rust: missing file: no index", index);
		// The name is remembered even though the file was not there -- the
		// constructor is well past the point of knowing it by the time it gives
		// up -- so both sides have it.
		check(missing.Filename != nullptr &&
		      std::strcmp(missing.Filename, "/tmp/cnc_mixfile_does_not_exist.mix") == 0,
		      "missing file: the name is still remembered", index);
		check(cnc_mixfile_is_available(rust) == 0, "rust: missing file", index);
		check(!MixFileClass::Offset("FILE000.BIN"), "missing file: no offset", index);
		CncMixfilePlacement place = {-1, -1};
		check(cnc_mixfile_offset("FILE000.BIN", &place) == 0, "rust: no offset", index);
		check(cnc_mixfile_cache(rust) == (int)missing.Cache((Buffer const *)nullptr),
		      "rust: caching a missing file agrees with the original", index);
		check(cnc_mixfile_count(rust) == 0, "rust: the index is still empty", index);
		cnc_mixfile_destroy(rust);
		index++;

		char junk[64];
		for (int i = 0; i < 64; i++) junk[i] = (char)(i * 7 + 3);
		write_file("/tmp/cnc_mixfile_junk.bin",
		           std::vector<uint8_t>(junk, junk + sizeof(junk)));
		MixFileClass garbage("/tmp/cnc_mixfile_junk.bin", nullptr);
		void *rustj = cnc_mixfile_open("/tmp/cnc_mixfile_junk.bin");
		// Both sides parse the same garbage header; what matters is that they
		// agree on what it says, even when it is wrong.
		check(garbage.Count == cnc_mixfile_count(rustj), "garbage: same count", index);
		check(garbage.DataSize == cnc_mixfile_data_size(rustj), "garbage: same size", index);
		check(garbage.DataStart == cnc_mixfile_data_start(rustj), "garbage: same start", index);
		cnc_mixfile_destroy(rustj);
		index++;
	}

	std::printf("==> the installed game's archives\n");
	{
		std::string const data = cnc_assets::SteamDataDir();
		char const *dirs[] = {"RED_ALERT/COUNTERSTRIKE/SETUP",
		                      "TIBERIAN_DAWN/CD1", "TIBERIAN_DAWN/CD2"};
		for (char const *dir : dirs) {
			std::string path = data + "/" + dir + "/SETUP.MIX";
			std::printf("  %s\n", path.c_str());
			compare_real_archive(path.c_str(), index);
		}
	}

	std::printf("  %d case groups  ok\n", index);
	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}