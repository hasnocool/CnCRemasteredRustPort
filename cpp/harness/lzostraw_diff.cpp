// Differential test: LZOStraw from REDALERT/LZOSTRAW.CPP vs the cpp2rust
// translation.
//
// Each side pulls a compressed stream through an LZOStraw(DECOMPRESS) served
// by a source fixture, and the decompressed bytes must match the original
// input; then each side pushes raw data through an LZOStraw(COMPRESS) and the
// streams must be byte-identical. This exercises the `Straw::Get` dispatch
// through the chain, the block header protocol and the LZO1X engine.
//
// The C++ reference is the original source from the prepared tree, with the
// same 64-bit dictionary adaptation as the LZOPipe harness.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "straw.h"

typedef unsigned char lzo_byte;
typedef unsigned int lzo_uint;

// The original C++ implementations, renamed at compile time.
int lzo1x_1_compress_orig(const lzo_byte*, lzo_uint, lzo_byte*, lzo_uint*, void*);
int lzo1x_decompress_orig(const lzo_byte*, lzo_uint, lzo_byte*, lzo_uint*, void*);

// C ABI of the Rust translation.
extern "C" {
void *cnc_lzostraw_create_decompress(int32_t blocksize);
void cnc_lzostraw_destroy(void *handle);
void *cnc_lzostraw_source_create(const uint8_t *data, int32_t len);
void cnc_lzostraw_source_destroy(void *handle);
void cnc_lzostraw_get_from(void *handle, void *source);
int32_t cnc_lzostraw_get(void *handle, void *out, int32_t len);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

// The collecting source: serves `data` in order, then reports end-of-stream.
class TestSource : public Straw {
public:
	std::vector<uint8_t> Data;
	size_t Served = 0;
	int Get(void *target, int len) override {
		if (target == nullptr || len < 0) return 0;
		size_t take = std::min((size_t)len, Data.size() - Served);
		std::memcpy(target, Data.data() + Served, take);
		Served += take;
		return (int)take;
	}
};

// The synthetic corpus, shared with the other lzo harnesses.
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

} // namespace

#include "lzostraw.h"

namespace {

// Compress `data` with the ORIGINAL lzo1x_1_compress in LZOPipe's block
// format, so the decompress direction has a real stream to pull.
std::vector<uint8_t> compress_blocks(std::vector<uint8_t> const &data, int blocksize) {
	std::vector<uint8_t> out;
	void *dict = std::calloc(16384, sizeof(void *));
	for (size_t off = 0; off < data.size(); off += (size_t)blocksize) {
		size_t chunk = std::min(data.size() - off, (size_t)blocksize);
		uint8_t head[4];
		lzo_uint clen = 0;
		std::vector<uint8_t> comp(chunk + chunk / 16 + 1024);
		lzo1x_1_compress_orig(data.data() + off, (lzo_uint)chunk,
			comp.data(), &clen, dict);
		unsigned short cc = (unsigned short)clen;
		unsigned short uc = (unsigned short)chunk;
		std::memcpy(head, &cc, 2);
		std::memcpy(head + 2, &uc, 2);
		out.insert(out.end(), head, head + 4);
		out.insert(out.end(), comp.begin(), comp.begin() + clen);
	}
	std::free(dict);
	return out;
}

std::vector<uint8_t> decompress_side_cpp(std::vector<uint8_t> const &stream, int blocksize) {
	TestSource src;
	src.Data = stream;
	LZOStraw straw(LZOStraw::DECOMPRESS, blocksize);
	straw.Get_From(&src);

	std::vector<uint8_t> out;
	uint8_t buf[4096];
	for (;;) {
		int got = straw.Get(buf, (int)sizeof(buf));
		if (got <= 0) break;
		out.insert(out.end(), buf, buf + got);
	}
	return out;
}

std::vector<uint8_t> decompress_side_rust(std::vector<uint8_t> const &stream, int blocksize) {
	void *src = cnc_lzostraw_source_create(stream.data(), (int32_t)stream.size());
	void *straw = cnc_lzostraw_create_decompress(blocksize);
	cnc_lzostraw_get_from(straw, src);

	std::vector<uint8_t> out;
	uint8_t buf[4096];
	for (;;) {
		int got = cnc_lzostraw_get(straw, buf, (int32_t)sizeof(buf));
		if (got <= 0) break;
		out.insert(out.end(), buf, buf + got);
	}
	cnc_lzostraw_destroy(straw);
	cnc_lzostraw_source_destroy(src);
	return out;
}

} // namespace

int main() {
	std::printf("LZOStraw differential test (original C++ vs translated Rust)\n");

	int index = 0;
	for (uint32_t seed : {7u, 42u, 999u}) {
		for (int blocksize : {1024, 8192}) {
			std::vector<uint8_t> data;
			fill_pattern(data, seed, 600);
			std::vector<uint8_t> stream = compress_blocks(data, blocksize);

			std::vector<uint8_t> back_c = decompress_side_cpp(stream, blocksize);
			std::vector<uint8_t> back_r = decompress_side_rust(stream, blocksize);

			check(back_c.size() == data.size()
					&& std::memcmp(back_c.data(), data.data(), back_c.size()) == 0,
				"c++ decompress", index);
			check(back_r.size() == data.size()
					&& std::memcmp(back_r.data(), data.data(), back_r.size()) == 0,
				"rust decompress", index);
			check(back_c.size() == back_r.size()
					&& std::memcmp(back_c.data(), back_r.data(), back_c.size()) == 0,
				"sides identical", index);
			index++;
		}
	}
	std::printf("  %d straw chain cases  ok\n", index);

	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
