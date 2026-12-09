// Differential test: MixFileClass from TIBERIANDAWN/MIXFILE.CPP vs the
// cpp2rust translation.
//
// `MixFileClass` is the Tiberian Dawn MIX archive reader -- the legacy format:
// a 6-byte header (`short count; long size;`), 12-byte index entries
// (`long CRC; long Offset; long Size;`, sorted by signed CRC), then the data.
// There is no digest and no encrypted index; those belong to the Red Alert
// reader, and its constants are not carried over.
//
// The archives are built here, byte for byte, so the expected header, index
// and data are known independently of either implementation. The checks cover
// the two things that can be silently wrong:
//
//   * the header/index layout -- `sizeof(FileHeader)` is 6 (a first reading
//     says 8 and the size field comes out of the padding), and
//     `sizeof(SubBlock)` is 12 (three Win32 32-bit longs, not 64-bit ones);
//   * the index and `Offset` -- a binary search keyed by the upper-cased
//     filename's CRC, whose reported offset is absolute while the archive is
//     uncached and data-relative once it is.
//
// Both sides are driven through a structurally identical `Snapshot`: `c_side`
// and `rust_side` take the same paths and the same queried names and record
// the same fields, and every recorded value is checked against the expected
// bytes *and* against the other side. The archive lists are process-wide
// statics in each implementation, so one archive is open per side at a time.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <algorithm>
#include <cctype>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

#define private public
#include "mixfile.h"
#undef private

#include "mixsample.h"

// C ABI of the Rust translation.
extern "C" {
typedef struct {
	int32_t offset;
	int32_t size;
	int32_t cached;
} CncMixfileTdPlacement;

void *cnc_mixfile_td_open(char const *filename);
void cnc_mixfile_td_destroy(void *handle);
int cnc_mixfile_td_is_linked(void const *handle);
int cnc_mixfile_td_count(void const *handle);
int cnc_mixfile_td_data_size(void const *handle);
char const *cnc_mixfile_td_filename(void const *handle);
int cnc_mixfile_td_entries(void const *handle, int32_t *out, int32_t capacity);
int cnc_mixfile_td_cache(void *handle);
int cnc_mixfile_td_is_cached(void const *handle);
int cnc_mixfile_td_free(void *handle);
int cnc_mixfile_td_byte_at(void const *handle, int32_t index);
int cnc_mixfile_td_offset(char const *filename, CncMixfileTdPlacement *placement);
int cnc_mixfile_td_crc(void const *buffer, int32_t length);
int32_t cnc_mixfile_td_file_header_size(void);
int32_t cnc_mixfile_td_sub_block_size(void);
}

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) {
		std::printf("FAIL %s (case %d)\n", what, index);
		failures++;
	}
}

void check_eq(int32_t got, int32_t want, char const *what, int index) {
	checks++;
	if (got != want) {
		std::printf("FAIL %s (case %d): got %d, want %d\n", what, index, got,
		            want);
		failures++;
	}
}

/// One embedded file: the name it is keyed by and the bytes it holds.
struct Entry {
	std::string name;
	std::vector<uint8_t> data;
};

int32_t crc_of(std::string const &name) {
	std::string upper(name);
	for (char & c : upper) c = (char)std::toupper((unsigned char)c);
	return (int32_t)Calculate_CRC(upper.data(), (int32_t)upper.size());
}

void put_short(std::vector<uint8_t> &out, int32_t value) {
	out.push_back((uint8_t)(value & 0xFF));
	out.push_back((uint8_t)((value >> 8) & 0xFF));
}

void put_long(std::vector<uint8_t> &out, int32_t value) {
	for (int i = 0; i < 4; i++) out.push_back((uint8_t)((value >> (8 * i)) & 0xFF));
}

/// The shipped layout: header, CRC-sorted index, data in the archive's own
/// storage order.
struct Row {
	int32_t crc;
	int32_t offset;
	int32_t size;
};

std::vector<Row> index_rows(std::vector<Entry> const &files) {
	std::vector<Row> rows;
	int32_t running = 0;
	for (Entry const & file : files) {
		Row row;
		row.crc = crc_of(file.name);
		row.offset = running;
		row.size = (int32_t)file.data.size();
		running += row.size;
		rows.push_back(row);
	}
	std::sort(rows.begin(), rows.end(),
	          [](Row const & a, Row const & b) { return a.crc < b.crc; });
	return rows;
}

std::vector<uint8_t> build_mix(std::vector<Entry> const &files) {
	std::vector<Row> rows = index_rows(files);
	int32_t total = 0;
	for (Row const & row : rows) total += row.size;

	std::vector<uint8_t> bytes;
	put_short(bytes, (int32_t)files.size());
	put_long(bytes, total);
	for (Row const & row : rows) {
		put_long(bytes, row.crc);
		put_long(bytes, row.offset);
		put_long(bytes, row.size);
	}
	for (Entry const & file : files) {
		bytes.insert(bytes.end(), file.data.begin(), file.data.end());
	}
	return bytes;
}

void fill(std::vector<uint8_t> &out, size_t len, uint32_t seed) {
	out.clear();
	for (size_t i = 0; i < len; i++) {
		seed = seed * 1103515245u + 12345u;
		out.push_back((uint8_t)(seed >> 16));
	}
}

void write_file(char const *path, std::vector<uint8_t> const &bytes) {
	if (FILE * f = std::fopen(path, "wb")) {
		std::fwrite(bytes.data(), 1, bytes.size(), f);
		std::fclose(f);
	}
}

std::vector<Entry> sample_files() {
	std::vector<Entry> files;
	Entry a;
	a.name = "FILE000.BIN";
	fill(a.data, 13, 0x1234);
	files.push_back(a);
	Entry b;
	b.name = "FILE001.BIN";
	fill(b.data, 50, 0x5678);
	files.push_back(b);
	Entry c;
	c.name = "ONLY.TXT";
	fill(c.data, 5, 0x9abc);
	files.push_back(c);
	return files;
}

/// One `Offset` result, as both implementations report it.
struct Lookup {
	int32_t found;
	int32_t offset;
	int32_t size;
	int32_t cached;
};

/// Everything either side records for one archive. `c_side` and `rust_side`
/// fill this same struct from the same inputs.
struct Snapshot {
	int32_t count;
	int32_t data_size;
	std::string filename;
	int32_t file_header_size;
	int32_t sub_block_size;
	int32_t linked;
	std::vector<int32_t> entries;  // CRC, Offset, Size per index row
	std::vector<Lookup> lookups;   // one per queried name, in order
	int32_t cache_result;          // -1 when Cache was not called
	int32_t cached_flag;
	std::vector<int32_t> data;     // every cached byte
};

bool cpp_linked(MixFileClass *object) {
	for (MixFileClass * ptr = MixFileClass::First; ptr != nullptr;
	     ptr = (MixFileClass *)ptr->Get_Next()) {
		if (ptr == object) return true;
	}
	return false;
}

/// The C++ side, over the shipped closure compiled with the stub file object.
Snapshot c_side(char const *path, std::vector<std::string> const &names,
                bool do_cache, bool read_data_size = true) {
	MixFileClass cpp(path);
	Snapshot snap;
	snap.count = cpp.Count;
	snap.data_size = read_data_size ? cpp.DataSize : -1;
	snap.filename = cpp.Filename ? cpp.Filename : "";
	snap.file_header_size = (int32_t)sizeof(MixFileClass::FileHeader);
	snap.sub_block_size = (int32_t)sizeof(MixFileClass::SubBlock);
	snap.linked = cpp_linked(&cpp) ? 1 : 0;
	snap.cache_result = -1;
	snap.cached_flag = 0;

	if (cpp.Buffer != nullptr) {
		for (int32_t i = 0; i < cpp.Count; i++) {
			snap.entries.push_back(cpp.Buffer[i].CRC);
			snap.entries.push_back(cpp.Buffer[i].Offset);
			snap.entries.push_back(cpp.Buffer[i].Size);
		}
	}

	if (do_cache) {
		snap.cache_result = cpp.Cache() ? 1 : 0;
		snap.cached_flag = cpp.Data != nullptr ? 1 : 0;
	}

	for (std::string const & name : names) {
		Lookup lookup = {0, -1, -1, 0};
		void * realptr = nullptr;
		int32_t offset = -1;
		int32_t size = -1;
		if (MixFileClass::Offset(name.c_str(), &realptr, nullptr, &offset,
		                         &size)) {
			lookup.found = 1;
			lookup.offset = offset;
			lookup.size = size;
			lookup.cached = realptr != nullptr ? 1 : 0;
		}
		snap.lookups.push_back(lookup);
	}

	if (do_cache && cpp.Data != nullptr) {
		uint8_t const * bytes = (uint8_t const *)cpp.Data;
		for (int32_t i = 0; i < cpp.DataSize; i++) {
			snap.data.push_back((int32_t)bytes[i]);
		}
	}

	cpp.Free();
	return snap;
}

/// The Rust side, over the same paths and queried names.
Snapshot rust_side(char const *path, std::vector<std::string> const &names,
                   bool do_cache, bool read_data_size = true) {
	void * rust = cnc_mixfile_td_open(path);
	Snapshot snap;
	snap.count = cnc_mixfile_td_count(rust);
	snap.data_size = read_data_size ? cnc_mixfile_td_data_size(rust) : -1;
	char const * name = cnc_mixfile_td_filename(rust);
	snap.filename = name ? name : "";
	snap.file_header_size = cnc_mixfile_td_file_header_size();
	snap.sub_block_size = cnc_mixfile_td_sub_block_size();
	snap.linked = cnc_mixfile_td_is_linked(rust);
	snap.cache_result = -1;
	snap.cached_flag = 0;

	if (snap.count > 0) {
		std::vector<int32_t> entries((size_t)snap.count * 3 + 3, -1);
		int32_t written =
		    cnc_mixfile_td_entries(rust, entries.data(), snap.count);
		for (int32_t i = 0; i < written; i++) {
			snap.entries.push_back(entries[(size_t)i * 3 + 0]);
			snap.entries.push_back(entries[(size_t)i * 3 + 1]);
			snap.entries.push_back(entries[(size_t)i * 3 + 2]);
		}
	}

	if (do_cache) {
		snap.cache_result = cnc_mixfile_td_cache(rust);
		snap.cached_flag = cnc_mixfile_td_is_cached(rust);
	}

	for (std::string const & query : names) {
		Lookup lookup = {0, -1, -1, 0};
		CncMixfileTdPlacement place = {-1, -1, -1};
		if (cnc_mixfile_td_offset(query.c_str(), &place) == 1) {
			lookup.found = 1;
			lookup.offset = place.offset;
			lookup.size = place.size;
			lookup.cached = place.cached;
		}
		snap.lookups.push_back(lookup);
	}

	if (do_cache && snap.cached_flag) {
		for (int32_t i = 0; i < snap.data_size; i++) {
			snap.data.push_back(cnc_mixfile_td_byte_at(rust, i));
		}
	}

	cnc_mixfile_td_free(rust);
	cnc_mixfile_td_destroy(rust);
	return snap;
}

/// `side` is the label the failing check prints ("c++" or "rust").
void check_snapshot(Snapshot const &snap, std::vector<Row> const &rows,
                    std::vector<uint8_t> const &expected_data,
                    std::vector<std::string> const &names,
                    std::string const &path, bool cached, char const *side,
                    int &index) {
	check_eq(snap.count, (int32_t)rows.size(), "header: count", index);
	int32_t total = 0;
	for (Row const & row : rows) total += row.size;
	check_eq(snap.data_size, total, "header: data size", index);
	check(snap.filename == path, "header: filename remembered", index);
	check_eq(snap.linked, 1, "linked into the archive list", index);
	(void)side;

	// The widths a first reading gets wrong.
	check_eq(snap.file_header_size, 6, "layout: sizeof(FileHeader) is 6", index);
	check_eq(snap.sub_block_size, 12, "layout: sizeof(SubBlock) is 12", index);
	check_eq((int32_t)sizeof(((MixFileClass::SubBlock *)0)->CRC), 4,
	         "layout: SubBlock::CRC is 32 bits", index);
	check_eq((int32_t)((char *)&((MixFileClass::SubBlock *)0)->Offset -
	                   (char *)&((MixFileClass::SubBlock *)0)->CRC),
	         4, "layout: SubBlock::Offset follows CRC", index);
	check_eq((int32_t)((char *)&((MixFileClass::SubBlock *)0)->Size -
	                   (char *)&((MixFileClass::SubBlock *)0)->Offset),
	         4, "layout: SubBlock::Size follows Offset", index);

	// The index, entry for entry.
	std::vector<int32_t> expected_entries;
	for (Row const & row : rows) {
		expected_entries.push_back(row.crc);
		expected_entries.push_back(row.offset);
		expected_entries.push_back(row.size);
	}
	check(snap.entries == expected_entries, "index: every CRC/Offset/Size",
	      index);

	// The lookups, one per queried name. The expected uncached offset is the
	// shipped `block.Offset + sizeof(FileHeader) + sizeof(SubBlock)*Count`.
	int32_t header = 6 + 12 * (int32_t)rows.size();
	for (size_t i = 0; i < snap.lookups.size(); i++) {
		Lookup const & lookup = snap.lookups[i];
		// The last query is the deliberately missing name.
		if (i + 1 == snap.lookups.size()) {
			check_eq(lookup.found, 0, "offset: missing name", index);
			continue;
		}
		Row const * match = nullptr;
		int32_t crc = crc_of(names[i]);
		for (Row const & candidate : rows) {
			if (candidate.crc == crc) {
				match = &candidate;
				break;
			}
		}
		if (match == nullptr) {
			check(false, "offset: queried name is not in the expected index",
			      index);
			continue;
		}
		Row const & row = *match;
		int32_t wanted_offset = cached ? row.offset : row.offset + header;
		check_eq(lookup.found, 1, "offset: found", index);
		check_eq(lookup.offset, wanted_offset, "offset: offset", index);
		check_eq(lookup.size, row.size, "offset: size", index);
		check_eq(lookup.cached, cached ? 1 : 0, "offset: resident flag", index);
	}

	if (cached) {
		check_eq(snap.cache_result, 1, "cache: succeeds", index);
		check_eq(snap.cached_flag, 1, "cache: data resident", index);
		check(snap.data == std::vector<int32_t>(expected_data.begin(),
		                                        expected_data.end()),
		      "cache: every data byte", index);
	} else {
		check_eq(snap.cache_result, -1, "cache: not called", index);
		check_eq(snap.cached_flag, 0, "cache: not resident", index);
		check(snap.data.empty(), "cache: no data recorded", index);
	}
}

/// Both sides recorded the same values. Every field is checked on BOTH sides.
void check_snapshots_equal(Snapshot const &c, Snapshot const &r, int &index) {
	check_eq(r.count, c.count, "sides: count", index);
	check_eq(r.data_size, c.data_size, "sides: data size", index);
	check(r.filename == c.filename, "sides: filename", index);
	check_eq(r.linked, c.linked, "sides: linked", index);
	check_eq(r.file_header_size, c.file_header_size, "sides: header size",
	         index);
	check_eq(r.sub_block_size, c.sub_block_size, "sides: index size", index);
	check(r.entries == c.entries, "sides: every index field", index);
	check_eq((int32_t)r.lookups.size(), (int32_t)c.lookups.size(),
	         "sides: lookup count", index);
	for (size_t i = 0; i < c.lookups.size() && i < r.lookups.size(); i++) {
		check_eq(r.lookups[i].found, c.lookups[i].found,
		         "sides: lookup found", index);
		check_eq(r.lookups[i].offset, c.lookups[i].offset,
		         "sides: lookup offset", index);
		check_eq(r.lookups[i].size, c.lookups[i].size,
		         "sides: lookup size", index);
		check_eq(r.lookups[i].cached, c.lookups[i].cached,
		         "sides: lookup resident", index);
	}
	check_eq(r.cache_result, c.cache_result, "sides: cache result", index);
	check_eq(r.cached_flag, c.cached_flag, "sides: cached flag", index);
	check(r.data == c.data, "sides: every cached byte", index);
	index++;
}

std::vector<std::string> lookup_names(std::vector<Entry> const &files) {
	std::vector<std::string> names;
	for (Entry const & file : files) {
		// Lower case, so the uppercasing in `Offset` is exercised.
		std::string lower(file.name);
		for (char & c : lower) c = (char)std::tolower((unsigned char)c);
		names.push_back(lower);
	}
	return names;
}

void compare_archive(char const *path, std::vector<Entry> const &files,
                     int &index) {
	std::vector<Row> rows = index_rows(files);
	std::vector<uint8_t> expected_data;
	for (Entry const & file : files) {
		expected_data.insert(expected_data.end(), file.data.begin(),
		                     file.data.end());
	}
	std::vector<std::string> names = lookup_names(files);
	names.push_back("NOT-THERE.BIN");

	Snapshot c_uncached = c_side(path, names, false);
	Snapshot r_uncached = rust_side(path, names, false);
	check_snapshot(c_uncached, rows, expected_data, names, path, false, "c++", index);
	check_snapshot(r_uncached, rows, expected_data, names, path, false, "rust", index);
	check_snapshots_equal(c_uncached, r_uncached, index);

	Snapshot c_cached = c_side(path, names, true);
	Snapshot r_cached = rust_side(path, names, true);
	check_snapshot(c_cached, rows, expected_data, names, path, true, "c++", index);
	check_snapshot(r_cached, rows, expected_data, names, path, true, "rust", index);
	check_snapshots_equal(c_cached, r_cached, index);
}

/// A file that is not there: the constructor assigns `Count`, the filename and
/// (on success only) the list link. It returns before assigning `DataSize`, so
/// the original's data size there is undefined and is not compared; the same
/// is true of `Cache`, which would allocate that undefined size.
void compare_missing(char const *path, int &index) {
	Snapshot c = c_side(path, {}, false, false);
	Snapshot r = rust_side(path, {}, false, false);
	check_eq(c.count, 0, "missing: count", index);
	check_eq(r.count, 0, "rust: missing: count", index);
	check(c.filename == path, "missing: name still remembered", index);
	check(r.filename == path, "rust: missing: name still remembered", index);
	check_eq(c.linked, 0, "missing: not linked", index);
	check_eq(r.linked, 0, "rust: missing: not linked", index);
	check_eq(r.count, c.count, "sides: missing count", index);
	check(r.filename == c.filename, "sides: missing filename", index);
	check_eq(r.linked, c.linked, "sides: missing linked", index);
	index++;
}

/// A 64-byte non-MIX file: both sides must read the same header bytes. The
/// index is truncated, so the tail of each table is whatever the allocator
/// gave it and is not compared.
void compare_garbage(char const *path, std::vector<uint8_t> const &junk,
                     int &index) {
	write_file(path, junk);
	Snapshot c = c_side(path, {}, false);
	Snapshot r = rust_side(path, {}, false);
	check_eq(c.count, r.count, "garbage: same count", index);
	check_eq(r.data_size, c.data_size, "garbage: same data size", index);
	check(c.filename == r.filename, "garbage: same filename", index);
	index++;
}

void compare_real_archive(char const *path, int &index) {
	std::vector<uint8_t> bytes;
	if (!cnc_assets::ReadFile(path, bytes)) {
		std::printf("  (skipped %s: not readable)\n", path);
		return;
	}
	// This reader only knows the legacy format; an extended (leading zero
	// count) archive is the Red Alert reader's shape and is not compared.
	if (bytes.size() < 6 || (bytes[0] == 0 && bytes[1] == 0)) {
		std::printf("  (skipped %s: not a legacy MIX)\n", path);
		return;
	}
	std::vector<cnc_assets::Entry> parsed;
	if (!cnc_assets::ParseMix(bytes, parsed) || parsed.empty()) {
		std::printf("  (skipped %s: index did not parse)\n", path);
		return;
	}
	int32_t start = 6 + (int32_t)parsed.size() * 12;

	std::vector<Row> rows;
	for (cnc_assets::Entry const & entry : parsed) {
		Row row;
		row.crc = (int32_t)entry.crc;
		row.offset = (int32_t)entry.offset - start;
		row.size = (int32_t)entry.size;
		rows.push_back(row);
	}
	std::vector<uint8_t> expected_data(bytes.begin() + start, bytes.end());
	std::vector<std::string> names;  // no name table on disk; header only

	Snapshot c = c_side(path, names, true);
	Snapshot r = rust_side(path, names, true);
	if (c.linked == 0 || r.linked == 0) {
		std::printf("  (skipped %s: not opened)\n", path);
		return;
	}
	check_snapshot(c, rows, expected_data, names, path, true, "c++", index);
	check_snapshot(r, rows, expected_data, names, path, true, "rust", index);
	check_snapshots_equal(c, r, index);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> archive built here: header, index, data\n");
	{
		std::vector<Entry> files = sample_files();
		std::vector<uint8_t> bytes = build_mix(files);
		write_file("/tmp/cnc_mixfile_td_built.mix", bytes);
		compare_archive("/tmp/cnc_mixfile_td_built.mix", files, index);
	}

	std::printf("==> a zero-length entry, and a missing archive\n");
	{
		std::vector<Entry> files;
		Entry empty;
		empty.name = "EMPTY.BIN";
		files.push_back(empty);
		Entry data;
		data.name = "DATA.BIN";
		data.data = {7, 8, 9};
		files.push_back(data);
		write_file("/tmp/cnc_mixfile_td_zero.mix", build_mix(files));
		compare_archive("/tmp/cnc_mixfile_td_zero.mix", files, index);

		std::remove("/tmp/cnc_mixfile_td_does_not_exist.mix");
		compare_missing("/tmp/cnc_mixfile_td_does_not_exist.mix", index);
	}

	std::printf("==> a file that is not a MIX\n");
	{
		std::vector<uint8_t> junk;
		for (int i = 0; i < 64; i++) junk.push_back((uint8_t)(i * 7 + 3));
		compare_garbage("/tmp/cnc_mixfile_td_junk.bin", junk, index);
	}

	std::printf("==> CRC cross-check\n");
	{
		char const *names[] = {"FILE000.BIN", "FILE001.BIN", "ONLY.TXT",
		                       "TEST.TXT", "abc"};
		for (char const *name : names) {
			std::string upper(name);
			for (char & c : upper) c = (char)std::toupper((unsigned char)c);
			int32_t cpp_crc =
			    (int32_t)Calculate_CRC(upper.data(), (int32_t)upper.size());
			check_eq(cnc_mixfile_td_crc(upper.data(), (int32_t)upper.size()),
			         cpp_crc, "crc: both sides hash the name", index);
			index++;
		}
	}

	std::printf("==> the installed game's legacy archives\n");
	{
		std::string const data = cnc_assets::SteamDataDir();
		char const *dirs[] = {"TIBERIAN_DAWN/CD1", "TIBERIAN_DAWN/CD2"};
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
