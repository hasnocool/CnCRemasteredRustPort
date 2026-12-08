// Read real game asset bytes out of the installed C&C Remastered Collection.
//
// Everything in the install lives in Westwood MIX archives. The classic on-disk
// header is:
//
//   short count;  long size;            // 6 bytes: embedded file count, data size
//   { long crc; long offset; long size; }[count]   // index, sorted by crc
//
// Some archives have an encrypted index (flags word != 0); the embedded data is
// never encrypted, but without the index it cannot be located, so this reader
// only handles plain archives. SETUP.MIX in the Red Alert install is plain and
// is what the harnesses sample.
//
// The reader loads blobs into memory; it never copies them into the repository,
// so no EA asset data is redistributed here.

#ifndef CNC_HARNESS_MIXSAMPLE_H
#define CNC_HARNESS_MIXSAMPLE_H

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <vector>

namespace cnc_assets {

inline std::string SteamDataDir()
{
	if (char const * env = std::getenv("CNC_STEAM_DATA")) return env;
	return std::string(std::getenv("HOME"))
		+ "/.local/share/Steam/steamapps/common/CnCRemastered/Data/CNCDATA";
}

inline bool ReadFile(char const * path, std::vector<uint8_t> & out)
{
	if (FILE * f = std::fopen(path, "rb")) {
		std::fseek(f, 0, SEEK_END);
		long size = std::ftell(f);
		std::fseek(f, 0, SEEK_SET);
		if (size <= 0) { std::fclose(f); return false; }
		out.resize((size_t)size);
		size_t got = std::fread(out.data(), 1, out.size(), f);
		std::fclose(f);
		out.resize(got);
		return got == (size_t)size;
	}
	return false;
}

// A plain MIX starts with a non-zero file count. An extended mix starts with a
// zero short followed by flag bits; bit 1 marks an encrypted index, which this
// reader cannot handle (the embedded data is never encrypted, but without the
// index it cannot be located).
inline bool IsPlainMix(std::vector<uint8_t> const & file)
{
	if (file.size() < 6) return false;
	bool extended = file[0] == 0 && file[1] == 0;
	if (extended && (file[3] & 0x02) != 0) return false;
	return true;
}

struct Entry {
	uint32_t crc;
	int64_t offset;
	int64_t size;
};

// Parses a plain MIX archive's index. Returns false (and explains why) for
// encrypted, truncated or non-MIX files.
inline bool ParseMix(std::vector<uint8_t> const & file, std::vector<Entry> & entries)
{
	if (file.size() < 6) return false;
	bool extended = file[0] == 0 && file[1] == 0;
	if (extended && (file[3] & 0x02) != 0) {
		std::fprintf(stderr, "  (skipped: mix index is encrypted)\n");
		return false;
	}

	// On-disk layout is `short count; long size;` = 6 bytes, then 12-byte index
	// entries. Verified against SETUP.MIX, where header + index lands exactly on
	// the end of the embedded data.
	uint16_t count = (uint16_t)(file[0] | (file[1] << 8));
	uint32_t datasize = file[2] | (file[3] << 8) | (file[4] << 16) | ((uint32_t)file[5] << 24);
	size_t header = 6;
	if (datasize + header + (size_t)count * 12 > file.size()) {
		std::fprintf(stderr, "  (skipped: mix header is inconsistent)\n");
		return false;
	}

	entries.clear();
	for (uint16_t i = 0; i < count; i++) {
		size_t p = header + (size_t)i * 12;
		Entry e;
		e.crc = (uint32_t)((uint32_t)file[p] | ((uint32_t)file[p + 1] << 8)
			| ((uint32_t)file[p + 2] << 16) | ((uint32_t)file[p + 3] << 24));
		e.offset = (int64_t)((uint32_t)file[p + 4] | ((uint32_t)file[p + 5] << 8)
			| ((uint32_t)file[p + 6] << 16) | ((uint32_t)file[p + 7] << 24));
		e.size = (int64_t)((uint32_t)file[p + 8] | ((uint32_t)file[p + 9] << 8)
			| ((uint32_t)file[p + 10] << 16) | ((uint32_t)file[p + 11] << 24));
		// Index offsets are relative to the start of the data section.
		e.offset += (int64_t)(header + (size_t)count * 12);
		entries.push_back(e);
	}
	return true;
}

// Loads up to `max_blobs` embedded files from a plain MIX archive.
inline std::vector<std::vector<uint8_t>> LoadMixBlobs(
	std::string const & mix_path, size_t max_blobs)
{
	std::vector<std::vector<uint8_t>> blobs;
	std::vector<uint8_t> file;
	if (!ReadFile(mix_path.c_str(), file)) return blobs;
	if (!IsPlainMix(file)) return blobs;
	std::vector<Entry> entries;
	if (!ParseMix(file, entries) || entries.empty()) return blobs;
	for (Entry const & e : entries) {
		if (blobs.size() >= max_blobs) break;
		if (e.size <= 0 || e.offset + e.size > (int64_t)file.size()) continue;
		blobs.emplace_back(file.begin() + e.offset, file.begin() + e.offset + e.size);
	}
	return blobs;
}

// Plain text assets from the install (game root and CD directories), for input
// variety.
inline std::vector<std::vector<uint8_t>> LoadIniFiles()
{
	std::vector<std::vector<uint8_t>> blobs;
	std::string const data = SteamDataDir();
	char const * names[] = {"CONQUER.INI", "REDALERT.INI", "RULES.INI"};
	char const * dirs[] = {"", "/RED_ALERT/CD1", "/TIBERIAN_DAWN/CD1"};
	for (char const * name : names) {
		for (char const * dir : dirs) {
			std::vector<uint8_t> bytes;
			// "<data>/../../name" is the game root, two levels above CNCDATA.
			std::string path = std::string(dir[0] == '\0' ? (data + "/../..").c_str()
				: (data + dir).c_str()) + "/" + name;
			if (!ReadFile(path.c_str(), bytes)) continue;
			blobs.push_back(std::move(bytes));
			break;
		}
	}
	return blobs;
}

} // namespace cnc_assets

#endif // CNC_HARNESS_MIXSAMPLE_H