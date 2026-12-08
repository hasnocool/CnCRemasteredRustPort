// Differential test: CRCEngine from REDALERT/CRC.CPP vs the cpp2rust translation.
//
// The C++ side uses cpp/extracted/crc (the same 32-bit-normalised extraction
// that cpp2rust consumed), compiled for x86_64. That extraction pins `long` to
// int32_t and provides `_lrotl`, so it reproduces the original Win32 semantics
// while linking against the 64-bit Rust library.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include "mixsample.h"

#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "crc.h"

extern "C" {
void *cnc_crc_create(int seed);
void cnc_crc_destroy(void *handle);
void cnc_crc_byte(void *handle, uint8_t byte);
int cnc_crc_buffer(void *handle, void const *data, int len);
int cnc_crc_value(void const *handle);
int cnc_crc_one_shot(int seed, void const *data, int len);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(uint32_t actual, uint32_t expected, char const *what, int len, int offset) {
	checks++;
	if (actual != expected) {
		std::printf("FAIL %s len=%d offset=%d: cpp=0x%08x rust=0x%08x\n",
			what, len, offset, expected, actual);
		failures++;
	}
}

uint32_t ref_block(uint32_t seed, uint8_t const *data, int len) {
	CRCEngine engine((cnc_long)seed);
	return (uint32_t)engine(data, len);
}

uint32_t ref_stream(uint32_t seed, uint8_t const *data, int len) {
	CRCEngine engine((cnc_long)seed);
	for (int i = 0; i < len; i++) engine((char)data[i]);
	return (uint32_t)engine();
}

// Compare block update, byte-at-a-time update, and the one-shot helper.
void compare(char const *label, uint32_t seed, std::vector<uint8_t> const &buffer, int offset, int len) {
	uint8_t const *data = buffer.data() + offset;

	uint32_t cpp_block = ref_block(seed, data, len);

	void *handle = cnc_crc_create((int)seed);
	int rust_block = cnc_crc_buffer(handle, data, len);
	check_eq((uint32_t)rust_block, cpp_block, label, len, offset);
	cnc_crc_destroy(handle);

	int rust_oneshot = cnc_crc_one_shot((int)seed, data, len);
	check_eq((uint32_t)rust_oneshot, cpp_block, "one-shot", len, offset);

	// Feed both engines one byte at a time and compare after every byte, so
	// the stateful API is checked at each prefix rather than only at the end.
	CRCEngine ref_stream_engine((cnc_long)seed);
	void *stream = cnc_crc_create((int)seed);
	for (int i = 0; i < len; i++) {
		uint8_t byte = data[i];
		ref_stream_engine((char)byte);
		cnc_crc_byte(stream, byte);
		check_eq((uint32_t)cnc_crc_value(stream), (uint32_t)ref_stream_engine(), "stream",
			i + 1, offset);
	}
	cnc_crc_destroy(stream);
}

} // namespace

int main() {
	std::printf("CRC differential test (original C++ semantics vs translated Rust)\n");

	uint32_t const seeds[] = {0u, 1u, 0x12345678u, 0x80000000u, 0xffffffffu};

	// Every length 0..=64, every 4-byte alignment, several seeds.
	for (uint32_t seed : seeds) {
		for (int len = 0; len <= 64; len++) {
			std::vector<uint8_t> buffer((size_t)len + 8);
			for (int i = 0; i < len + 8; i++) buffer[i] = (uint8_t)(i * 37 + 11);
			for (int offset = 0; offset < 4; offset++) {
				compare("pattern", seed, buffer, offset, len);
			}
		}
	}

	// Real installed assets: bytes the game actually ships.
	std::string mixDir = cnc_assets::SteamDataDir() + "/RED_ALERT/COUNTERSTRIKE/SETUP";
	std::vector<std::vector<uint8_t>> blobs = cnc_assets::LoadMixBlobs(
		mixDir + "/SETUP.MIX", 71);
	if (blobs.empty()) {
		std::printf("  (no real assets found at %s; set CNC_STEAM_DATA)\n", mixDir.c_str());
	} else {
		size_t total = 0;
		for (std::vector<uint8_t> & blob : blobs) {
			size_t limit = 65536;
			if (blob.size() > limit) blob.resize(limit);
			for (int offset = 0; offset < 4; offset++) compare("mix-asset", 0x1234u, blob, offset, (int)blob.size());
			total += blob.size();
		}
		for (std::vector<uint8_t> & ini : cnc_assets::LoadIniFiles()) {
			compare("ini-asset", 0, ini, 0, (int)ini.size());
			total += ini.size();
		}
		std::printf("  real assets: %zu blobs, %zu bytes\n", blobs.size(), total);
	}

	// Full byte range and a larger pseudo-random buffer.
	{
		std::vector<uint8_t> all(256);
		for (int i = 0; i < 256; i++) all[i] = (uint8_t)i;
		for (uint32_t seed : seeds) {
			for (int offset = 0; offset < 4; offset++) compare("all-bytes", seed, all, offset, 256);
		}
	}
	{
		std::vector<uint8_t> big(4096 + 8);
		uint32_t x = 0x9e3779b9u;
		for (size_t i = 0; i < big.size(); i++) {
			x = x * 1664525u + 1013904223u;
			big[i] = (uint8_t)(x >> 24);
		}
		for (uint32_t seed : seeds) {
			for (int offset = 0; offset < 4; offset++) {
				compare("pseudo-random", seed, big, offset, 4096);
			}
		}
	}

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
