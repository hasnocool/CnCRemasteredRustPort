// Differential test: the LZO1X codecs from the C&C Remastered tree vs the
// cpp2rust translation.
//
// The REFERENCE is the original goto-based source (LZO1X_C.CPP / LZO1X_D.CPP
// from the prepared tree), because the extraction restructured both functions
// into state machines before translation -- this harness is what proves that
// rewrite byte-for-byte. See docs/hybrid-migration.md, "the lzo family".
//
// Both sides see the same inputs: synthetic patterns with runs, repeats and
// long matches, plus real asset bytes from the installed game's SETUP.MIX.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "mixsample.h"

typedef unsigned char lzo_byte;
typedef unsigned int lzo_uint;

// The original C++ implementations, from the prepared lowercase tree.
int lzo1x_1_compress_orig(const lzo_byte*, lzo_uint, lzo_byte*, lzo_uint*, void*);
int lzo1x_decompress_orig(const lzo_byte*, lzo_uint, lzo_byte*, lzo_uint*, void*);

// C ABI of the Rust translation.
extern "C" {
int cnc_lzo1xc_compress(const uint8_t *in, uint32_t in_len, uint8_t *out,
	uint32_t *out_len, void *wrkmem);
int cnc_lzo1xd_decompress(const uint8_t *in, uint32_t in_len, uint8_t *out,
	uint32_t *out_len, void *wrkmem);
}

namespace {

int failures = 0;
int checks = 0;


void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

int const LZO_E_OK = 0;

// 16384 pointers of dictionary, per LZO1X_MEM_COMPRESS.
void *new_dict() { return std::calloc(16384, sizeof(void *)); }

// The synthetic corpus: runs, short repeats, long matches and noise, so every
// match shape (M1..M4) and every literal-run encoding is exercised.
void fill_pattern(std::vector<uint8_t> &data, uint32_t seed, int iterations) {
	for (int i = 0; i < iterations; i++) {
		seed = seed * 1103515245u + 12345u;
		switch (seed % 5) {
		case 0: case 1:
			for (int k = 0; k < 8; k++) data.push_back((uint8_t)(seed >> 16));
			break;
		case 2:
			for (int k = 0; k < 4; k++) data.push_back((uint8_t)(seed >> 24));
			break;
		case 3:
			data.push_back((uint8_t)(seed >> 8));
			break;
		case 4: {
			if (data.empty()) { data.push_back((uint8_t)(seed >> 8)); break; }
			size_t back = (seed >> 12) % data.size();
			for (int k = 0; k < 3 + (int)((seed >> 20) % 40) && back < data.size(); k++, back++)
				data.push_back(data[back]);
			break;
		}
		}
	}
}

void run_case(std::vector<uint8_t> const &data, char const *what, int index) {
	std::vector<uint8_t> comp_c(data.size() + data.size() / 16 + 1024, 0);
	std::vector<uint8_t> comp_r(comp_c.size(), 0);
	lzo_uint clen_c = 0, clen_r = 0;
	void *dict_c = new_dict(), *dict_r = new_dict();

	int rc_c = lzo1x_1_compress_orig(data.data(), (lzo_uint)data.size(),
		comp_c.data(), &clen_c, dict_c);
	int rc_r = cnc_lzo1xc_compress(data.data(), (uint32_t)data.size(),
		comp_r.data(), (uint32_t *)&clen_r, dict_r);
	check(rc_c == LZO_E_OK && rc_r == LZO_E_OK, "compress rc", index);
	check(clen_c == clen_r, "compress length", index);
	check(std::memcmp(comp_c.data(), comp_r.data(), clen_c) == 0, "compress bytes", index);

	// Both decompressors on the original's stream.
	std::vector<uint8_t> out_c(data.size() + 64, 0), out_r(data.size() + 64, 0), out_x(data.size() + 64, 0);
	lzo_uint dlen_c = 0, dlen_r = 0, dlen_x = 0;
	int rd_c = lzo1x_decompress_orig(comp_c.data(), (lzo_uint)clen_c, out_c.data(), &dlen_c, nullptr);
	int rd_x = lzo1x_decompress_orig(comp_r.data(), (lzo_uint)clen_r, out_x.data(), &dlen_x, nullptr);
	int rd_r = cnc_lzo1xd_decompress(comp_c.data(), (uint32_t)clen_c, out_r.data(), (uint32_t *)&dlen_r, nullptr);
	check(rd_c == LZO_E_OK && rd_x == LZO_E_OK && rd_r == LZO_E_OK, "decompress rc", index);
	check(dlen_c == dlen_r && dlen_c == dlen_x, "decompress length", index);
	check(std::memcmp(out_c.data(), out_r.data(), dlen_c) == 0, "decompress vs rust", index);
	check(std::memcmp(out_c.data(), out_x.data(), dlen_c) == 0, "decompress stream swap", index);
	check(dlen_c == data.size() && std::memcmp(out_c.data(), data.data(), dlen_c) == 0,
		"round trip", index);

	std::free(dict_c);
	std::free(dict_r);
}

} // namespace

// The original C++ implementations are linked from the prepared tree with the
// -D renames lzo1x_1_compress -> lzo1x_1_compress_orig and
// lzo1x_decompress -> lzo1x_decompress_orig (see the compile command in
// cpp/harness/run.sh), so only declarations are needed here.

int main() {
	std::printf("LZO1X differential test (original C++ vs translated Rust)\n");

	// Synthetic patterns across sizes that straddle the block boundaries:
	// tiny (in_len <= 13 hits lzo1x_1_compress's small-input path), medium,
	// and several blocks' worth.
	int index = 0;
	for (uint32_t seed : {7u, 42u, 1234u, 999u, 31337u}) {
		std::vector<uint8_t> data;
		fill_pattern(data, seed, 2);
		run_case(data, "tiny", index); index++;

		data.clear();
		fill_pattern(data, seed, 200);
		run_case(data, "medium", index); index++;

		data.clear();
		fill_pattern(data, seed, 3000);
		run_case(data, "large", index); index++;
	}
	std::printf("  %d synthetic cases  ok\n", index);
	std::fflush(stdout);

	// Real asset bytes from the installed game.
	{
		std::string mixPath = cnc_assets::SteamDataDir()
			+ "/RED_ALERT/COUNTERSTRIKE/SETUP/SETUP.MIX";
		std::vector<uint8_t> mix;
		if (cnc_assets::ReadFile(mixPath.c_str(), mix) && mix.size() > 4096) {
			// Chunk the archive into sizes around the decompressor's shapes.
			size_t asset_start = index;
			for (size_t span : {(size_t)64, (size_t)4096, (size_t)65536, mix.size()}) {
				if (span > mix.size()) continue;
				run_case(std::vector<uint8_t>(mix.begin(), mix.begin() + span),
					"asset", index);
				index++;
			}
			std::printf("  %d asset cases from SETUP.MIX (%zu bytes)  ok\n",
				index - asset_start, mix.size());
		} else {
			std::printf("  (SETUP.MIX not found; asset cases skipped)\n");
			std::fflush(stdout);
		}
	}

	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
