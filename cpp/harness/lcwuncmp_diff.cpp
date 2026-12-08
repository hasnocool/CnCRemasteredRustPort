// Differential test: LCW_Uncompress from REDALERT/LCWUNCMP.CPP vs the cpp2rust
// translation.
//
// This is the *other* LCW decoder in the tree (LCW.CPP's `LCW_Uncomp`, migrated
// in the LCW harness, is the newer one). Both are in use, so both are checked.
//
// Like the LCW harness, the compressor is assembly (LCWUNCMP.ASM) and cannot run
// here, so the test carries a small LZ encoder that emits only command
// sequences the decoder accepts.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include "mixsample.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

// Reference: the pre-transformed extraction in cpp/extracted/lcwuncmp.
// It is declared `extern "C"` there, so match that linkage here.
extern "C" uint32_t LCW_Uncompress(void *source, void *dest, uint32_t length);

// Rust translation, C ABI.
extern "C" {
unsigned long cnc_lcw_uncompress(void const *source, void *dest, unsigned int length);
}

namespace {

constexpr size_t kSlack = 64;   // the long-run opcode can overwrite the end
constexpr size_t kWindow = 4096;
constexpr int kMinMatch = 3;
constexpr int kMaxMatch = 63;
constexpr size_t kMaxRun = 0xFFFF;
constexpr size_t kHashBits = 15;

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

class Encoder {
	public:
		std::vector<uint8_t> out;

		Encoder() : head_(1u << kHashBits, 0), prev_(kWindow, 0) {}

		void Compress(uint8_t const * src, size_t n) {
			size_t literal_start = 0;
			for (size_t i = 0; i < n;) {
				// Long runs of a single byte (the decoder's word-doubling path).
				if (n - i >= 16) {
					uint8_t b = src[i];
					size_t run = 1;
					while (i + run < n && src[i + run] == b && run < kMaxRun) run++;
					if (run >= 16) {
						FlushLiterals(src, literal_start, i);
						PutRun(b, run);
						i += run;
						literal_start = i;
						continue;
					}
				}

				size_t offset = 0;
				int len = FindMatch(src, n, i, offset);
				if (len >= kMinMatch) {
					FlushLiterals(src, literal_start, i);
					EmitMatch(offset, len);
					i += (size_t)len;
					literal_start = i;
				} else {
					i++;
				}
			}
			FlushLiterals(src, literal_start, n);
			out.push_back(0x80);   // end of data
		}

	private:
		void FlushLiterals(uint8_t const * src, size_t start, size_t end) {
			while (start < end) {
				size_t n = end - start;
				if (n > 63) n = 63;
				out.push_back((uint8_t)(0x80 | n));   // medium copy from source
				for (size_t i = 0; i < n; i++) out.push_back(src[start + i]);
				start += n;
			}
		}

		void EmitMatch(size_t offset, int len) {
			if (len <= 10 && offset <= 0x0FFF) {
				// short copy from destination
				out.push_back((uint8_t)(((size_t)(len - 3) << 4) | ((offset >> 8) & 0x0F)));
				out.push_back((uint8_t)(offset & 0xFF));
				return;
			}
			if (len <= kMaxMatch) {
				// medium copy from destination: 0xC0 | (count - 3), count = 3..63
				out.push_back((uint8_t)(0xC0 | (size_t)(len - 3)));
				out.push_back((uint8_t)(offset & 0xFF));
				out.push_back((uint8_t)((offset >> 8) & 0xFF));
				return;
			}
			// long copy from destination
			out.push_back(0xFF);
			out.push_back((uint8_t)(len & 0xFF));
			out.push_back((uint8_t)((len >> 8) & 0xFF));
			out.push_back((uint8_t)(offset & 0xFF));
			out.push_back((uint8_t)((offset >> 8) & 0xFF));
		}

		void PutRun(uint8_t b, size_t len) {
			out.push_back(0xFE);
			out.push_back((uint8_t)(len & 0xFF));
			out.push_back((uint8_t)((len >> 8) & 0xFF));
			out.push_back(b);
		}

		int FindMatch(uint8_t const * src, size_t n, size_t i, size_t & best_offset) const {
			if (i + kMinMatch > n) return 0;
			uint32_t h = Hash(src + i);
			uint32_t cand = head_[h];
			int best = 0;
			size_t limit = n - i;
			if (limit > (size_t)kMaxMatch) limit = (size_t)kMaxMatch;
			size_t floor = (i > kWindow) ? i - kWindow : 0;
			int chain = 0;
			while (cand != 0 && chain++ < 128) {
				size_t pos = cand - 1;
				if (pos < floor) break;
				int len = 0;
				while ((size_t)len < limit && src[pos + len] == src[i + len]) len++;
				if (len > best) { best = len; best_offset = i - pos; }
				cand = prev_[pos & (kWindow - 1)];
			}
			return best;
		}

		void Insert(uint8_t const * src, size_t n, size_t i) {
			if (i + kMinMatch > n) return;
			uint32_t h = Hash(src + i);
			prev_[i & (kWindow - 1)] = head_[h];
			head_[h] = (uint32_t)(i + 1);
		}

		uint32_t Hash(uint8_t const * p) const {
			uint32_t v = ((uint32_t)p[0] << 16) | ((uint32_t)p[1] << 8) | (uint32_t)p[2];
			return (v * 2654435761u) >> (32 - kHashBits);
		}

		std::vector<uint32_t> head_;
		std::vector<uint32_t> prev_;
};

void RunLabel(char const *label, int index, std::vector<uint8_t> const &packed,
	std::vector<uint8_t> const &expected)
{
	size_t cap = expected.size() + kSlack;
	std::vector<uint8_t> cpp_out(cap, 0xAA), rs_out(cap, 0x55);
	uint32_t cpp_n = LCW_Uncompress((void*)packed.data(), cpp_out.data(), 0);
	uint32_t rs_n = cnc_lcw_uncompress(packed.data(), rs_out.data(), 0);
	check(cpp_n == rs_n, "return value", index);
	check(cpp_n == expected.size(), "written length", index);
	check(std::memcmp(cpp_out.data(), expected.data(), expected.size()) == 0, "reference bytes",
		index);
	check(std::memcmp(cpp_out.data(), rs_out.data(), (size_t)cpp_n) == 0, "reference vs rust",
		index);
	(void)label;
}

} // namespace

int main() {
	std::printf("LCW (uncmp) differential test (original C++ vs translated Rust)\n");

	// Real installed assets, compressed by the encoder above and round-tripped by
	// both decoders.
	std::string mixDir = cnc_assets::SteamDataDir() + "/RED_ALERT/COUNTERSTRIKE/SETUP";
	std::vector<std::vector<uint8_t>> blobs = cnc_assets::LoadMixBlobs(
		mixDir + "/SETUP.MIX", 71);
	if (blobs.empty()) {
		std::printf("  (no real assets found at %s; set CNC_STEAM_DATA)\n", mixDir.c_str());
	} else {
		int index = 0;
		size_t total = 0;
		for (std::vector<uint8_t> & blob : blobs) {
			size_t limit = 65536;
			if (blob.size() > limit) blob.resize(limit);
			Encoder encoder;
			encoder.Compress(blob.data(), blob.size());
			std::vector<uint8_t> packed = encoder.out;
			packed.push_back('J'); packed.push_back('U');
			packed.push_back('N'); packed.push_back('K');
			RunLabel("mix-asset", index++, packed, blob);
			total += blob.size();
		}
		for (std::vector<uint8_t> & ini : cnc_assets::LoadIniFiles()) {
			Encoder encoder;
			encoder.Compress(ini.data(), ini.size());
			std::vector<uint8_t> packed = encoder.out;
			packed.push_back(0);
			RunLabel("ini-asset", index++, packed, ini);
			total += ini.size();
		}
		std::printf("  real assets: %zu blobs, %zu bytes of asset data  ok\n", blobs.size(), total);
	}

	// Every length 0..=300 of non-repeating data: the encoder then emits only
	// literal runs, which exercises the decoder's 1..63-byte literal opcodes and
	// the multi-run boundary.
	{
		int index = 100000;
		for (int len = 0; len <= 300; len++) {
			std::vector<uint8_t> payload(len);
			for (int i = 0; i < len; i++) payload[i] = (uint8_t)((i * 251) & 0xFF);
			Encoder encoder;
			encoder.Compress(payload.data(), payload.size());
			std::vector<uint8_t> packed = encoder.out;
			packed.push_back('J');
			packed.push_back('U');
			packed.push_back('N');
			packed.push_back('K');
			RunLabel("literal-lengths", index++, packed, payload);
		}
		std::printf("  literal lengths 0..300  ok\n");
	}

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}