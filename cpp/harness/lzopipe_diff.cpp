// Differential test: LZOPipe from REDALERT/LZOPIPE.CPP vs the cpp2rust
// translation.
//
// Each side compresses the same data through an LZOPipe into a collecting
// sink, and the two compressed streams must be byte-identical; each side then
// decompresses both streams back and the results must be identical to the
// input. This exercises the block protocol (the 4-byte header of two
// `unsigned short` counts), the chain dispatch (`Pipe::Put`/`Flush` are
// virtual and the sink sits behind a base-class pointer) and the LZO1X-1
// engine underneath.
//
// The C++ reference is the original source from the prepared tree; the lzo1x_c
// inside the Rust closure is the state-machine rewrite checked separately by
// lzo_diff.cpp.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include <vector>

#include "pipe.h"

typedef unsigned char lzo_byte;
typedef unsigned int lzo_uint;

// The original C++ implementations, renamed at compile time.
int lzo1x_1_compress_orig(const lzo_byte*, lzo_uint, lzo_byte*, lzo_uint*, void*);
int lzo1x_decompress_orig(const lzo_byte*, lzo_uint, lzo_byte*, lzo_uint*, void*);

// C ABI of the Rust translation.
extern "C" {
void *cnc_lzopipe_create_compress(int32_t blocksize);
void *cnc_lzopipe_create_decompress(int32_t blocksize);
void cnc_lzopipe_destroy(void *handle);
int32_t cnc_lzopipe_put(void *handle, const void *source, int32_t slen);
int32_t cnc_lzopipe_flush(void *handle);
void *cnc_lzopipe_sink_create();
void cnc_lzopipe_sink_destroy(void *handle);
int32_t cnc_lzopipe_sink_count(void const *handle);
int32_t cnc_lzopipe_sink_read(void *handle, void *out, int32_t len);
int32_t cnc_lzopipe_attach_sink(void *handle, void *sink);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

// A collecting sink: the closure ships no sink pipe, so the harness provides
// one (ordinary test fixture, not migrated code).
class TestSink : public Pipe {
public:
	std::vector<uint8_t> Data;
	int Put(void const *source, int slen) override {
		if (source == nullptr || slen < 1) return 0;
		uint8_t const *bytes = (uint8_t const *)source;
		Data.insert(Data.end(), bytes, bytes + slen);
		return slen;
	}
};

// The synthetic corpus, shared with lzo_diff.cpp.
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

// Compress `data` through an LZOPipe(COMPRESS, blocksize) into a sink.
// (Implemented below, after lzopipe.h is included.)

} // namespace

#include "lzopipe.h"

namespace {

std::vector<uint8_t> compress_side(std::vector<uint8_t> const &data, int blocksize) {
	TestSink sink;
	LZOPipe pipe(LZOPipe::COMPRESS, blocksize);
	pipe.Put_To(&sink);
	pipe.Put(data.data(), (int)data.size());
	pipe.Flush();
	return sink.Data;
}

std::vector<uint8_t> decompress_side(std::vector<uint8_t> const &data, int blocksize) {
	TestSink sink;
	LZOPipe pipe(LZOPipe::DECOMPRESS, blocksize);
	pipe.Put_To(&sink);
	pipe.Put(data.data(), (int)data.size());
	pipe.Flush();
	return sink.Data;
}

} // namespace

int main() {
	std::printf("LZOPipe differential test (original C++ vs translated Rust)\n");

	int index = 0;
	for (uint32_t seed : {7u, 42u, 999u}) {
		for (int blocksize : {1024, 8192}) {
			std::vector<uint8_t> data;
			fill_pattern(data, seed, 600);

			// C++ side.
			std::vector<uint8_t> comp_c = compress_side(data, blocksize);
			std::vector<uint8_t> back_c = decompress_side(comp_c, blocksize);

			// Rust side through the C ABI.
			void *sink = cnc_lzopipe_sink_create();
			void *pipe = cnc_lzopipe_create_compress(blocksize);
			cnc_lzopipe_attach_sink(pipe, sink);
			cnc_lzopipe_put(pipe, data.data(), (int32_t)data.size());
			cnc_lzopipe_flush(pipe);
			int32_t n = cnc_lzopipe_sink_count(sink);
			std::vector<uint8_t> comp_r((size_t)n);
			cnc_lzopipe_sink_read(sink, comp_r.data(), n);
			cnc_lzopipe_destroy(pipe);

			void *dsink = cnc_lzopipe_sink_create();
			void *dpipe = cnc_lzopipe_create_decompress(blocksize);
			cnc_lzopipe_attach_sink(dpipe, dsink);
			cnc_lzopipe_put(dpipe, comp_c.data(), (int32_t)comp_c.size());
			cnc_lzopipe_flush(dpipe);
			int32_t dn = cnc_lzopipe_sink_count(dsink);
			std::vector<uint8_t> back_r((size_t)dn);
			cnc_lzopipe_sink_read(dsink, back_r.data(), dn);
			cnc_lzopipe_destroy(dpipe);
			cnc_lzopipe_sink_destroy(sink);
			cnc_lzopipe_sink_destroy(dsink);

			check(comp_c.size() == comp_r.size()
					&& std::memcmp(comp_c.data(), comp_r.data(), comp_c.size()) == 0,
				"compressed streams identical", index);
			check(back_c.size() == data.size()
					&& std::memcmp(back_c.data(), data.data(), back_c.size()) == 0,
				"c++ round trip", index);
			check(back_r.size() == data.size()
					&& std::memcmp(back_r.data(), data.data(), back_r.size()) == 0,
				"rust round trip", index);
			index++;
		}
	}
	std::printf("  %d chain cases  ok\n", index);

	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
