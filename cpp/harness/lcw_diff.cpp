// Differential test: LCW_Uncomp from REDALERT/LCW.CPP vs the cpp2rust translation.
//
// The real compressor is assembly (LCWCOMP.ASM) and cannot run here, so the
// test contains a small LZ encoder that emits only command sequences the
// decoder accepts. Compression is lossless, so the decompressed position of a
// byte equals its source position, which is what the decoder's "copy from
// destination" offsets refer to.
//
// Inputs are real assets read from the installed game (see mixsample.h), so no
// EA data is redistributed in this repository. When the install is not present
// the asset section is skipped and only the hand-crafted command coverage runs.
//
// Build/run via `cpp/harness/run.sh` from the repository root.

#include "mixsample.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

// Reference implementation (the pre-transformed extraction in cpp/extracted/lcw).
int LCW_Uncomp(void const * source, void * dest, unsigned long length);

// Rust translation, C ABI.
extern "C" {
int cnc_lcw_uncomp(void const * source, void * dest, unsigned int length);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const * what, int index) {
	checks++;
	if (!ok) {
		std::printf("FAIL %s (case %d)\n", what, index);
		failures++;
	}
}

// ---------------------------------------------------------------------------
// Encoder: produces a valid LCW stream for arbitrary input.
// ---------------------------------------------------------------------------

constexpr size_t kWindow = 4096;    // back-reference window (offsets are 16 bit)
constexpr int kMinMatch = 3;
constexpr int kMaxMatch = 63;       // medium copy: count 3..63
constexpr size_t kMaxRun = 0xFFFF;  // long-run count is 16 bit
constexpr size_t kHashBits = 15;

struct Decoded { std::vector<uint8_t> bytes; };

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

// ---------------------------------------------------------------------------
// Comparison helpers
// ---------------------------------------------------------------------------

// The long-run opcode can write a few bytes past the logical end (the original
// word-doubling store), so the destination buffers carry slack.
constexpr size_t kSlack = 64;

// Runs both implementations with the destination buffer misaligned by `align`
// bytes, which is what the long-run opcode's alignment code depends on.
void RunLabel(char const * label, int index, std::vector<uint8_t> const & packed,
	std::vector<uint8_t> const & expected, size_t dest_cap, size_t align = 0)
{
	if (dest_cap < expected.size() + kSlack) dest_cap = expected.size() + kSlack;
	dest_cap += align;
	std::vector<uint8_t> cpp_out(dest_cap, 0xAA);
	std::vector<uint8_t> rs_out(dest_cap, 0x55);
	uint8_t * cpp_dest = cpp_out.data() + align;
	uint8_t * rs_dest = rs_out.data() + align;
	int cpp_n = LCW_Uncomp(packed.data(), cpp_dest, 0);
	int rs_n = cnc_lcw_uncomp(packed.data(), rs_dest, 0);

	check(cpp_n == rs_n, "return value", index);
	check(cpp_n >= 0 && (size_t)cpp_n == expected.size(), "written length", index);
	check(std::memcmp(cpp_dest, expected.data(), expected.size()) == 0,
		"reference bytes", index);
	check(std::memcmp(cpp_dest, rs_dest, (size_t)cpp_n) == 0,
		"reference vs rust", index);
	(void)label;
}

void CompareAsset(char const * label, int index, std::vector<uint8_t> const & plain)
{
	Encoder encoder;
	encoder.Compress(plain.data(), plain.size());
	std::vector<uint8_t> packed = encoder.out;
	// Trailing bytes after the end marker must be ignored by both.
	packed.push_back('J');
	packed.push_back('U');
	packed.push_back('N');
	packed.push_back('K');
	RunLabel(label, index, packed, plain, plain.size() + kSlack);
}

// ---------------------------------------------------------------------------
// Hand-crafted streams: every opcode at least once
// ---------------------------------------------------------------------------

struct Case {
	std::string name;
	std::vector<uint8_t> packed;
	std::vector<uint8_t> expected;
	size_t align = 0;   // destination misalignment in bytes
};

// Builder for hand-crafted streams. Keeping the packet bytes and the expected
// output next to each other is the point: the two opcodes that copy from the
// destination use different offset origins, which is easy to get wrong by hand.
//
//   medium / long copy from dest: offset from the START of the destination
//   short copy from dest:         offset back from the CURRENT position
struct Builder {
	std::vector<uint8_t> p;
	std::vector<uint8_t> e;

	void literal(uint8_t const * bytes, size_t n) {
		while (n) {
			size_t take = n > 63 ? 63 : n;
			p.push_back((uint8_t)(0x80 | take));
			for (size_t i = 0; i < take; i++) p.push_back(bytes[i]);
			for (size_t i = 0; i < take; i++) e.push_back(bytes[i]);
			bytes += take;
			n -= take;
		}
	}

	void literal_run(size_t n, uint8_t value) {
		while (n) {
			size_t take = n > 63 ? 63 : n;
			p.push_back((uint8_t)(0x80 | take));
			for (size_t i = 0; i < take; i++) p.push_back(value);
			for (size_t i = 0; i < take; i++) e.push_back(value);
			n -= take;
		}
	}

	void medium_copy(size_t count, size_t offset) {   // count 3..63
		p.push_back((uint8_t)(0xC0 | (count - 3)));
		p.push_back((uint8_t)(offset & 0xFF));
		p.push_back((uint8_t)((offset >> 8) & 0xFF));
		for (size_t i = 0; i < count; i++) e.push_back(e[offset + i]);
	}

	void long_copy(size_t count, size_t offset) {     // count 1..65535
		p.push_back(0xFF);
		p.push_back((uint8_t)(count & 0xFF));
		p.push_back((uint8_t)((count >> 8) & 0xFF));
		p.push_back((uint8_t)(offset & 0xFF));
		p.push_back((uint8_t)((offset >> 8) & 0xFF));
		for (size_t i = 0; i < count; i++) e.push_back(e[offset + i]);
	}

	void short_copy(size_t count, size_t back) {       // count 3..10, back <= 4095
		p.push_back((uint8_t)(((count - 3) << 4) | ((back >> 8) & 0x0F)));
		p.push_back((uint8_t)(back & 0xFF));
		for (size_t i = 0; i < count; i++) e.push_back(e[e.size() - back]);
	}

	void run(uint8_t value, size_t count) {            // count 1..65535
		p.push_back(0xFE);
		p.push_back((uint8_t)(count & 0xFF));
		p.push_back((uint8_t)((count >> 8) & 0xFF));
		p.push_back(value);
		for (size_t i = 0; i < count; i++) e.push_back(value);
	}

	void end() { p.push_back(0x80); }
};

std::vector<Case> CraftedCases()
{
	std::vector<Case> cases;
	auto add = [&](char const * name, size_t align, void (* build)(Builder &)) {
		(void)align;
		Builder b;
		build(b);
		cases.push_back(Case{std::string(name), std::move(b.p), std::move(b.e), align});
	};

	add("all-opcodes", 0, [](Builder & b) {
		uint8_t const seed[4] = {100, 101, 102, 103};
		b.literal(seed, sizeof(seed));
		b.medium_copy(6, 1);
		b.long_copy(5, 1);
		b.run(0x77, 10);
		b.short_copy(6, 12);
		b.end();
	});

	for (int align = 0; align < 4; align++) {
		// Long run at every destination alignment: exercises the
		// `dest_ptr + 4 - (dest_ptr & 3)` alignment and word-doubling path.
		char name[32];
		std::snprintf(name, sizeof(name), "run-align-%d", align);
		add(name, (size_t)align, [](Builder & b) {
			b.run(0x5A, 100);
			b.end();
		});
	}

	add("long-run-odd", 0, [](Builder & b) {
		// Odd run length: the aligned fill, the word loop and the tail all run.
		b.run(0xC3, 129);
		b.end();
	});

	add("short-copy-matrix", 0, [](Builder & b) {
		// Every short-copy count, over a base long enough for the offsets.
		b.literal_run(256, 0x11);
		for (int count = 3; count <= 10; count++) {
			for (size_t back = 1; back <= 256; back *= 3) {
				b.short_copy((size_t)count, back);
			}
		}
		b.end();
	});

	add("forward-copies", 0, [](Builder & b) {
		// Forward, self-overlapping copies from the destination base.
		b.literal_run(8, 0x40);
		b.medium_copy(63, 0);
		b.medium_copy(5, 3);
		b.long_copy(300, 1);
		b.short_copy(10, 5);
		b.end();
	});

	return cases;
}

} // namespace

int main() {
	std::printf("LCW differential test (original C++ vs translated Rust)\n");

	int index = 0;
	for (Case & c : CraftedCases()) {
		RunLabel(c.name.c_str(), index++, c.packed, c.expected, c.expected.size() + kSlack, c.align);
		std::printf("  %-18s %zu bytes -> %zu bytes  ok\n", c.name.c_str(), c.packed.size(), c.expected.size());
	}

	// Real installed assets, compressed by the encoder above and round-tripped.
	std::string mixDir = cnc_assets::SteamDataDir() + "/RED_ALERT/COUNTERSTRIKE/SETUP";
	std::string mix = mixDir + "/SETUP.MIX";
	std::vector<std::vector<uint8_t>> blobs = cnc_assets::LoadMixBlobs(mix, 71);
	if (blobs.empty()) {
		std::printf("  (no real assets found at %s; set CNC_STEAM_DATA)\n", mixDir.c_str());
	} else {
		size_t total = 0;
		for (std::vector<uint8_t> & blob : blobs) {
			size_t limit = 65536;
			if (blob.size() > limit) blob.resize(limit);
			CompareAsset("mix-asset", index++, blob);
			total += blob.size();
		}
		std::printf("  %-18s %zu blobs, %zu bytes of real asset data  ok\n", "mix-assets",
			blobs.size(), total);
	}

	for (std::vector<uint8_t> & ini : cnc_assets::LoadIniFiles()) {
		CompareAsset("ini-asset", index++, ini);
		std::printf("  %-18s %zu bytes  ok\n", "ini-assets", ini.size());
	}

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}